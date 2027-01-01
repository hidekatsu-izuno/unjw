//! JAXP sources, results, and identity transformations.

mod access;
mod errors;
mod settings;
mod sources;
mod stax_copy;
mod handlers;
use super::validation::stax;
pub(super) mod system;

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{AbstractHeapType, BlockType, HeapType, Instruction as W, RefType, ValType};

use crate::{
    java::classfile::{ABSTRACT, INTERFACE, PUBLIC, STATIC},
    wasm::archive_runtime::{Import, document as doc, transform as tr},
};

use super::{
    Builtin, Class,
    Class::*,
    EXTERN, Linker, PAYLOAD, cast, dom, exceptions, field, instance, nonnull, read_stream,
    standard,
    streams::{handle, reject, store, template},
    throw, virtual_call,
};

const NONE: W<'static> = W::RefNull(HeapType::Abstract {
    shared: false,
    ty: AbstractHeapType::None,
});
const NO_HANDLE: W<'static> = W::RefNull(RefType::EXTERNREF.heap_type);
const ARGUMENT: Builtin = Builtin::IllegalArgumentException;
const TRANSFORM: Builtin = Builtin::Document(TransformError);
const CONFIGURATION: Builtin = Builtin::Document(TransformConfigurationError);
const FACTORY_ERROR: Builtin = Builtin::Document(TransformFactoryError);
const SAX: Builtin = Builtin::Document(SaxParsingError);
const GET_NODE: &str = "()Lorg/w3c/dom/Node;";
const SET_NODE: &str = "(Lorg/w3c/dom/Node;)V";
const GET_STRING: &str = "()Ljava/lang/String;";
const SET_STRING: &str = "(Ljava/lang/String;)V";
const SECURE_PROCESSING: &str = "http://javax.xml.XMLConstants/feature/secure-processing";

const BYTE_STREAM: u32 = 0;
const CHAR_STREAM: u32 = 1;
pub(super) const SYSTEM_ID: u32 = 2;
pub(super) const PUBLIC_ID: u32 = 3;
pub(super) const ENCODING: u32 = 4;

const SHEET: u32 = 5;
const OPTIONS: u32 = 0;
const RESOLVER: u32 = 1;
const LISTENER: u32 = 2;

#[derive(Clone, Copy)]
pub(super) enum Op {
    Associated,
    Parameter(bool),
    Output(bool),
    Clear,
    Located(bool),
    Location(bool),
    Forward(u8),
    FactoryCause(bool),
    FactoryMessage,
    Abstract,
    Constructor,
    FileId,
    Empty,
    SaxInit,
    SaxId(bool),
    SaxConvert,
    StaxInit(bool),
    ImmutableId,
    Factory(u8),
    NewTransformer,
    CompileSheet(bool),
    Instantiate(bool),
    Stylesheet,
    Handler(handlers::Factory),
    Finish(bool),
    FilterParse,
    Get(u32),
    Set(u32, bool),
    SystemId(bool),
    SimpleInit(u32, bool),
    DomResultInit(u8, bool),
    DomResultSet(bool),
    SourceInit(u32, bool),
    GetProperty,
    SetProperty,
    Reset,
    Feature(bool),
    Run,
    ParseInput(bool),
    Metadata(i32, bool),
    Standalone(bool),
    Listener(bool),
    Resolver(bool),
}

impl Op {
    runtime_methods! {
        class, name, descriptor => Self;
        (TransformFactory, "getAssociatedStylesheet", "(Ljavax/xml/transform/Source;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)Ljavax/xml/transform/Source;") => Self::Associated,
        (TransformFactory, "getAttribute", "(Ljava/lang/String;)Ljava/lang/Object;") => Self::Parameter(false),
        (TransformFactory, "setAttribute", "(Ljava/lang/String;Ljava/lang/Object;)V") => Self::Parameter(true),
        (Transformer, "getParameter", "(Ljava/lang/String;)Ljava/lang/Object;") => Self::Parameter(false),
        (Transformer, "setParameter", "(Ljava/lang/String;Ljava/lang/Object;)V") => Self::Parameter(true),
        (Transformer, "clearParameters", "()V") => Self::Clear,
        (Transformer, "getOutputProperties", "()Ljava/util/Properties;") => Self::Output(false),
        (Transformer, "setOutputProperties", "(Ljava/util/Properties;)V") => Self::Output(true),
        (TransformError | TransformConfigurationError, "<init>", "(Ljava/lang/String;Ljavax/xml/transform/SourceLocator;)V" | "(Ljava/lang/String;Ljavax/xml/transform/SourceLocator;Ljava/lang/Throwable;)V") => Self::Located(descriptor.contains("Throwable")),
        (TransformError, "getLocator", "()Ljavax/xml/transform/SourceLocator;") => Self::Get(errors::LOCATOR),
        (TransformError, "setLocator", "(Ljavax/xml/transform/SourceLocator;)V") => Self::Set(errors::LOCATOR,false),
        (TransformError, "getException" | "getCause", "()Ljava/lang/Throwable;") => Self::Get(exceptions::CAUSE_FIELD),
        (TransformError, "getLocationAsString" | "getMessageAndLocation", GET_STRING) => Self::Location(name=="getMessageAndLocation"),
        (TransformError, "initCause", "(Ljava/lang/Throwable;)Ljava/lang/Throwable;") => Self::Forward(0),
        (TransformError, "printStackTrace", "()V") => Self::Forward(1),
        (TransformError, "printStackTrace", "(Ljava/io/PrintStream;)V") => Self::Forward(2),
        (TransformError, "printStackTrace", "(Ljava/io/PrintWriter;)V") => Self::Forward(3),
        (TransformFactoryError | ParserFactoryError, "<init>", "(Ljava/lang/Exception;)V" | "(Ljava/lang/Exception;Ljava/lang/String;)V") => Self::FactoryCause(descriptor.contains("String")),
        (TransformFactoryError | ParserFactoryError, "getCause", "()Ljava/lang/Throwable;") => Self::Get(exceptions::CAUSE_FIELD),
        (TransformFactoryError | ParserFactoryError, "getException", "()Ljava/lang/Exception;") => Self::Get(exceptions::CAUSE_FIELD),
        (TransformFactoryError | ParserFactoryError, "getMessage", GET_STRING) => Self::FactoryMessage,
        (SourceLocator, "getPublicId", "()Ljava/lang/String;") => Self::Abstract,
        (SourceLocator, "getSystemId", "()Ljava/lang/String;") => Self::Abstract,
        (SourceLocator, "getLineNumber", "()I") => Self::Abstract,
        (SourceLocator, "getColumnNumber", "()I") => Self::Abstract,
        (DomLocator, "getOriginatingNode", "()Lorg/w3c/dom/Node;") => Self::Abstract,
        (TransformSink | TemplatesSink, "setSystemId", SET_STRING) => Self::Set(3, false),
        (TransformSink | TemplatesSink, "getSystemId", GET_STRING) => Self::Get(3),
        (TransformSink, "getTransformer", "()Ljavax/xml/transform/Transformer;") => Self::Get(4),
        (TransformSink, "setResult", "(Ljavax/xml/transform/Result;)V") => Self::Set(5, true),
        (TemplatesSink, "getTemplates", "()Ljavax/xml/transform/Templates;") => Self::Get(5),
        (TransformSink | TemplatesSink, "endDocument", "()V") => Self::Finish(class == TemplatesSink),
        (TransformFilter, "parse", "(Lorg/xml/sax/InputSource;)V") => Self::FilterParse,
        (TransformerHandler, "setResult", "(Ljavax/xml/transform/Result;)V") => Self::Abstract,
        (TransformerHandler, "setSystemId", "(Ljava/lang/String;)V") => Self::Abstract,
        (TransformerHandler, "getSystemId", "()Ljava/lang/String;") => Self::Abstract,
        (TransformerHandler, "getTransformer", "()Ljavax/xml/transform/Transformer;") => Self::Abstract,
        (TemplatesHandler, "getTemplates", "()Ljavax/xml/transform/Templates;") => Self::Abstract,
        (TemplatesHandler, "setSystemId", "(Ljava/lang/String;)V") => Self::Abstract,
        (TemplatesHandler, "getSystemId", "()Ljava/lang/String;") => Self::Abstract,
        (SaxFilter, "setParent", "(Lorg/xml/sax/XMLReader;)V") => Self::Abstract,
        (SaxFilter, "getParent", "()Lorg/xml/sax/XMLReader;") => Self::Abstract,
        (XmlEventConsumer, "add", "(Ljavax/xml/stream/events/XMLEvent;)V") => Self::Abstract,
        (XmlEventWriter, "flush", "()V") => Self::Abstract,
        (XmlEventWriter, "close", "()V") => Self::Abstract,
        (XmlEventWriter, "add", "(Ljavax/xml/stream/events/XMLEvent;)V") => Self::Abstract,
        (XmlEventWriter, "add", "(Ljavax/xml/stream/XMLEventReader;)V") => Self::Abstract,
        (XmlEventWriter, "getPrefix", "(Ljava/lang/String;)Ljava/lang/String;") => Self::Abstract,
        (XmlEventWriter, "setPrefix", "(Ljava/lang/String;Ljava/lang/String;)V") => Self::Abstract,
        (XmlEventWriter, "setDefaultNamespace", "(Ljava/lang/String;)V") => Self::Abstract,
        (XmlEventWriter, "setNamespaceContext", "(Ljavax/xml/namespace/NamespaceContext;)V") => Self::Abstract,
        (XmlEventWriter, "getNamespaceContext", "()Ljavax/xml/namespace/NamespaceContext;") => Self::Abstract,
        (XmlStreamWriter, "writeStartElement", "(Ljava/lang/String;)V") => Self::Abstract,
        (XmlStreamWriter, "writeStartElement", "(Ljava/lang/String;Ljava/lang/String;)V") => Self::Abstract,
        (XmlStreamWriter, "writeStartElement", "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V") => Self::Abstract,
        (XmlStreamWriter, "writeEmptyElement", "(Ljava/lang/String;Ljava/lang/String;)V") => Self::Abstract,
        (XmlStreamWriter, "writeEmptyElement", "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V") => Self::Abstract,
        (XmlStreamWriter, "writeEmptyElement", "(Ljava/lang/String;)V") => Self::Abstract,
        (XmlStreamWriter, "writeEndElement", "()V") => Self::Abstract,
        (XmlStreamWriter, "writeEndDocument", "()V") => Self::Abstract,
        (XmlStreamWriter, "close", "()V") => Self::Abstract,
        (XmlStreamWriter, "flush", "()V") => Self::Abstract,
        (XmlStreamWriter, "writeAttribute", "(Ljava/lang/String;Ljava/lang/String;)V") => Self::Abstract,
        (XmlStreamWriter, "writeAttribute", "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V") => Self::Abstract,
        (XmlStreamWriter, "writeAttribute", "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V") => Self::Abstract,
        (XmlStreamWriter, "writeNamespace", "(Ljava/lang/String;Ljava/lang/String;)V") => Self::Abstract,
        (XmlStreamWriter, "writeDefaultNamespace", "(Ljava/lang/String;)V") => Self::Abstract,
        (XmlStreamWriter, "writeComment", "(Ljava/lang/String;)V") => Self::Abstract,
        (XmlStreamWriter, "writeProcessingInstruction", "(Ljava/lang/String;)V") => Self::Abstract,
        (XmlStreamWriter, "writeProcessingInstruction", "(Ljava/lang/String;Ljava/lang/String;)V") => Self::Abstract,
        (XmlStreamWriter, "writeCData", "(Ljava/lang/String;)V") => Self::Abstract,
        (XmlStreamWriter, "writeDTD", "(Ljava/lang/String;)V") => Self::Abstract,
        (XmlStreamWriter, "writeEntityRef", "(Ljava/lang/String;)V") => Self::Abstract,
        (XmlStreamWriter, "writeStartDocument", "()V") => Self::Abstract,
        (XmlStreamWriter, "writeStartDocument", "(Ljava/lang/String;)V") => Self::Abstract,
        (XmlStreamWriter, "writeStartDocument", "(Ljava/lang/String;Ljava/lang/String;)V") => Self::Abstract,
        (XmlStreamWriter, "writeCharacters", "(Ljava/lang/String;)V") => Self::Abstract,
        (XmlStreamWriter, "writeCharacters", "([CII)V") => Self::Abstract,
        (XmlStreamWriter, "getPrefix", "(Ljava/lang/String;)Ljava/lang/String;") => Self::Abstract,
        (XmlStreamWriter, "setPrefix", "(Ljava/lang/String;Ljava/lang/String;)V") => Self::Abstract,
        (XmlStreamWriter, "setDefaultNamespace", "(Ljava/lang/String;)V") => Self::Abstract,
        (XmlStreamWriter, "setNamespaceContext", "(Ljavax/xml/namespace/NamespaceContext;)V") => Self::Abstract,
        (XmlStreamWriter, "getNamespaceContext", "()Ljavax/xml/namespace/NamespaceContext;") => Self::Abstract,
        (XmlStreamWriter, "getProperty", "(Ljava/lang/String;)Ljava/lang/Object;") => Self::Abstract,
        (TemplatesImpl,"newTransformer","()Ljavax/xml/transform/Transformer;")=>Self::Instantiate(false),
        (TemplatesImpl,"getOutputProperties","()Ljava/util/Properties;")=>Self::Instantiate(true),
        (Templates, "newTransformer", "()Ljavax/xml/transform/Transformer;") => Self::Abstract,
        (Templates, "getOutputProperties", "()Ljava/util/Properties;") => Self::Abstract,
        (SaxTransformFactory, "newTransformerHandler", "(Ljavax/xml/transform/Source;)Ljavax/xml/transform/sax/TransformerHandler;") => Self::Handler(handlers::Factory::Source),
        (SaxTransformFactory, "newTransformerHandler", "(Ljavax/xml/transform/Templates;)Ljavax/xml/transform/sax/TransformerHandler;") => Self::Handler(handlers::Factory::Templates),
        (SaxTransformFactory, "newTransformerHandler", "()Ljavax/xml/transform/sax/TransformerHandler;") => Self::Handler(handlers::Factory::Identity),
        (SaxTransformFactory, "newTemplatesHandler", "()Ljavax/xml/transform/sax/TemplatesHandler;") => Self::Handler(handlers::Factory::Compiler),
        (SaxTransformFactory, "newXMLFilter", "(Ljavax/xml/transform/Source;)Lorg/xml/sax/XMLFilter;") => Self::Handler(handlers::Factory::FilterSource),
        (SaxTransformFactory, "newXMLFilter", "(Ljavax/xml/transform/Templates;)Lorg/xml/sax/XMLFilter;") => Self::Handler(handlers::Factory::FilterTemplates),
        (TransformFactory | Transformer | SaxTransformFactory, "<init>", "()V") => Self::Constructor,
        (DomSource | StreamSource | TransformSource | SaxSource | StaxSource | InputSource, "isEmpty", "()Z") => Self::Empty,
        (StreamSource | StreamResult, "<init>" | "setSystemId", "(Ljava/io/File;)V") => Self::FileId,
        (SaxSource | SaxResult, "<init>", "()V") => Self::SimpleInit(0, false),
        (SaxSource, "<init>", "(Lorg/xml/sax/XMLReader;Lorg/xml/sax/InputSource;)V") => Self::SaxInit,
        (SaxSource, "<init>" | "setInputSource", "(Lorg/xml/sax/InputSource;)V") => Self::Set(1,false),
        (SaxSource, "getInputSource", "()Lorg/xml/sax/InputSource;") => Self::Get(1),
        (SaxSource, "setXMLReader", "(Lorg/xml/sax/XMLReader;)V") => Self::Set(0,false),
        (SaxSource, "getXMLReader", "()Lorg/xml/sax/XMLReader;") => Self::Get(0),
        (SaxSource, "setSystemId", SET_STRING) => Self::SaxId(true),
        (SaxSource, "getSystemId", GET_STRING) => Self::SaxId(false),
        (SaxSource, "sourceToInputSource", "(Ljavax/xml/transform/Source;)Lorg/xml/sax/InputSource;") => Self::SaxConvert,
        (SaxResult, "<init>" | "setHandler", "(Lorg/xml/sax/ContentHandler;)V") => Self::Set(0,false),
        (SaxResult, "setLexicalHandler", "(Lorg/xml/sax/ext/LexicalHandler;)V") => Self::Set(1,false),
        (SaxResult, "getHandler", "()Lorg/xml/sax/ContentHandler;") => Self::Get(0),
        (SaxResult, "getLexicalHandler", "()Lorg/xml/sax/ext/LexicalHandler;") => Self::Get(1),
        (SaxResult, "setSystemId", SET_STRING) => Self::Set(2,false),
        (SaxResult | StaxResult | StaxSource, "getSystemId", GET_STRING) => Self::Get(2),
        (StaxSource | StaxResult, "setSystemId", SET_STRING) => Self::ImmutableId,
        (StaxSource, "<init>", "(Ljavax/xml/stream/XMLEventReader;)V" | "(Ljavax/xml/stream/XMLStreamReader;)V") => Self::StaxInit(descriptor.contains("XMLEvent")),
        (StaxSource, "getXMLEventReader", "()Ljavax/xml/stream/XMLEventReader;") => Self::Get(0),
        (StaxSource, "getXMLStreamReader", "()Ljavax/xml/stream/XMLStreamReader;") => Self::Get(1),
        (StaxResult, "<init>", "(Ljavax/xml/stream/XMLEventWriter;)V" | "(Ljavax/xml/stream/XMLStreamWriter;)V") => Self::StaxInit(descriptor.contains("XMLEvent")),
        (StaxResult, "getXMLEventWriter", "()Ljavax/xml/stream/XMLEventWriter;") => Self::Get(0),
        (StaxResult, "getXMLStreamWriter", "()Ljavax/xml/stream/XMLStreamWriter;") => Self::Get(1),
        (TransformFactory, "newInstance", "()Ljavax/xml/transform/TransformerFactory;") => Self::Factory(0),
        (TransformFactory, "newDefaultInstance", "()Ljavax/xml/transform/TransformerFactory;") => Self::Factory(1),
        (TransformFactory, "newInstance", "(Ljava/lang/String;Ljava/lang/ClassLoader;)Ljavax/xml/transform/TransformerFactory;") => Self::Factory(2),
        (TransformFactory, "newTransformer", "()Ljavax/xml/transform/Transformer;") => Self::NewTransformer,
        (TransformFactory, "newTransformer", "(Ljavax/xml/transform/Source;)Ljavax/xml/transform/Transformer;") => Self::CompileSheet(false),
        (TransformFactory, "newTemplates", "(Ljavax/xml/transform/Source;)Ljavax/xml/transform/Templates;") => Self::CompileSheet(true),
        (TransformFactory, "getFeature", "(Ljava/lang/String;)Z") => Self::Feature(false),
        (TransformFactory, "setFeature", "(Ljava/lang/String;Z)V") => Self::Feature(true),
        (Transformer, "transform", "(Ljavax/xml/transform/Source;Ljavax/xml/transform/Result;)V") => Self::Run,
        (Transformer, "setOutputProperty", "(Ljava/lang/String;Ljava/lang/String;)V") => Self::SetProperty,
        (Transformer, "getOutputProperty", "(Ljava/lang/String;)Ljava/lang/String;") => Self::GetProperty,
        (Transformer, "reset", "()V") => Self::Reset,
        (Transformer | TransformFactory, "setURIResolver", "(Ljavax/xml/transform/URIResolver;)V") => Self::Resolver(true),
        (Transformer | TransformFactory, "getURIResolver", "()Ljavax/xml/transform/URIResolver;") => Self::Resolver(false),
        (Transformer | TransformFactory, "setErrorListener", "(Ljavax/xml/transform/ErrorListener;)V") => Self::Listener(true),
        (Transformer | TransformFactory, "getErrorListener", "()Ljavax/xml/transform/ErrorListener;") => Self::Listener(false),
        (UriResolver, "resolve", "(Ljava/lang/String;Ljava/lang/String;)Ljavax/xml/transform/Source;") => Self::Stylesheet,
        (TransformErrorListener, "warning" | "error" | "fatalError", "(Ljavax/xml/transform/TransformerException;)V") => Self::Stylesheet,
        (TransformSource | TransformResult | DomSource | StreamSource | DomResult | StreamResult | InputSource, "getSystemId", GET_STRING) => Self::SystemId(false),
        (TransformSource | TransformResult | DomSource | StreamSource | DomResult | StreamResult | InputSource, "setSystemId", SET_STRING) => Self::SystemId(true),
        (DomSource, "<init>", "()V") => Self::SimpleInit(0, false),
        (DomSource, "<init>", SET_NODE) => Self::SimpleInit(0, true),
        (DomSource, "<init>", "(Lorg/w3c/dom/Node;Ljava/lang/String;)V") => Self::SourceInit(0, true),
        (DomSource, "setNode", SET_NODE) => Self::Set(0, false),
        (DomSource, "getNode", GET_NODE) => Self::Get(0),
        (DomResult, "<init>", "()V") => Self::DomResultInit(0, false),
        (DomResult, "<init>", SET_NODE) => Self::DomResultInit(1, false),
        (DomResult, "<init>", "(Lorg/w3c/dom/Node;Ljava/lang/String;)V") => Self::DomResultInit(1, true),
        (DomResult, "<init>", "(Lorg/w3c/dom/Node;Lorg/w3c/dom/Node;)V") => Self::DomResultInit(2, false),
        (DomResult, "<init>", "(Lorg/w3c/dom/Node;Lorg/w3c/dom/Node;Ljava/lang/String;)V") => Self::DomResultInit(2, true),
        (DomResult, "setNode", SET_NODE) => Self::DomResultSet(false),
        (DomResult, "getNode", GET_NODE) => Self::Get(0),
        (DomResult, "setNextSibling", SET_NODE) => Self::DomResultSet(true),
        (DomResult, "getNextSibling", GET_NODE) => Self::Get(1),
        (StreamSource | StreamResult | InputSource, "<init>", "()V") => Self::SimpleInit(0, false),
        (StreamSource | StreamResult | InputSource, "<init>", SET_STRING) => Self::SimpleInit(SYSTEM_ID, true),
        (StreamSource | InputSource, "<init>", "(Ljava/io/InputStream;)V") => Self::SimpleInit(BYTE_STREAM, true),
        (StreamSource | InputSource, "<init>", "(Ljava/io/Reader;)V") => Self::SimpleInit(CHAR_STREAM, true),
        (StreamSource, "<init>", "(Ljava/io/InputStream;Ljava/lang/String;)V") => Self::SourceInit(BYTE_STREAM, true),
        (StreamSource, "<init>", "(Ljava/io/Reader;Ljava/lang/String;)V") => Self::SourceInit(CHAR_STREAM, true),
        (StreamSource | InputSource, "getInputStream" | "getByteStream", "()Ljava/io/InputStream;") => Self::Get(BYTE_STREAM),
        (StreamSource | InputSource, "setInputStream" | "setByteStream", "(Ljava/io/InputStream;)V") => Self::Set(BYTE_STREAM, false),
        (StreamSource | InputSource, "getReader" | "getCharacterStream", "()Ljava/io/Reader;") => Self::Get(CHAR_STREAM),
        (StreamSource | InputSource, "setReader" | "setCharacterStream", "(Ljava/io/Reader;)V") => Self::Set(CHAR_STREAM, false),
        (StreamSource | InputSource, "getPublicId", GET_STRING) => Self::Get(PUBLIC_ID),
        (StreamSource | InputSource, "setPublicId", SET_STRING) => Self::Set(PUBLIC_ID, false),
        (InputSource, "getEncoding", GET_STRING) => Self::Get(ENCODING),
        (InputSource, "setEncoding", SET_STRING) => Self::Set(ENCODING, false),
        (StreamResult, "<init>", "(Ljava/io/OutputStream;)V") => Self::SimpleInit(BYTE_STREAM, true),
        (StreamResult, "<init>", "(Ljava/io/Writer;)V") => Self::SimpleInit(CHAR_STREAM, true),
        (StreamResult, "getOutputStream", "()Ljava/io/OutputStream;") => Self::Get(BYTE_STREAM),
        (StreamResult, "setOutputStream", "(Ljava/io/OutputStream;)V") => Self::Set(BYTE_STREAM, false),
        (StreamResult, "getWriter", "()Ljava/io/Writer;") => Self::Get(CHAR_STREAM),
        (StreamResult, "setWriter", "(Ljava/io/Writer;)V") => Self::Set(CHAR_STREAM, false),
        (Builder, "parse", "(Lorg/xml/sax/InputSource;)Lorg/w3c/dom/Document;") => Self::ParseInput(true),
        (Builder, "parse", "(Ljava/io/InputStream;Ljava/lang/String;)Lorg/w3c/dom/Document;") => Self::ParseInput(false),
        (Document | DocumentImpl, "getXmlVersion", GET_STRING) => Self::Metadata(tr::VERSION, false),
        (Document | DocumentImpl, "setXmlVersion", SET_STRING) => Self::Metadata(tr::VERSION, true),
        (Document | DocumentImpl, "getXmlEncoding", GET_STRING) => Self::Metadata(tr::ENCODING, false),
        (Document | DocumentImpl, "getInputEncoding", GET_STRING) => Self::Metadata(tr::INPUT_ENCODING, false),
        (Document | DocumentImpl, "getDocumentURI", GET_STRING) => Self::Metadata(tr::URI, false),
        (Document | DocumentImpl, "setDocumentURI", SET_STRING) => Self::Metadata(tr::URI, true),
        (Document | DocumentImpl, "getXmlStandalone", "()Z") => Self::Standalone(false),
        (Document | DocumentImpl, "setXmlStandalone", "(Z)V") => Self::Standalone(true),
    }

    pub(super) fn find(class: Class, name: &str, descriptor: &str) -> Option<Self> {
        Self::operation(class, name, descriptor)
    }

    pub(super) fn flags(self, owner: Class) -> u16 {
        if matches!(self, Self::Constructor) {
            return crate::java::classfile::PROTECTED;
        }
        PUBLIC
            | if matches!(self, Self::Factory(_) | Self::SaxConvert) {
                STATIC
            } else if owner.access() & INTERFACE != 0 && !matches!(self, Self::Empty) {
                ABSTRACT
            } else {
                0
            }
    }

    pub(super) fn since(self) -> u16 {
        if matches!(self, Self::Factory(1) | Self::Empty) {
            11
        } else {
            8
        }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        owner: Class,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        if owner.access() & INTERFACE != 0 && !matches!(self, Self::Empty) {
            code.push(W::Unreachable);
            return Ok(Vec::new());
        }
        match self {
            Self::Associated => return associated(linker, code),
            Self::Parameter(write) => {
                return settings::parameter(class, owner == TransformFactory, write, linker, code);
            }
            Self::Output(write) => return settings::output(class, write, linker, code),
            Self::Clear => {
                field(class, SHEET, 0, code);
                code.extend([
                    W::Call(linker.import(Import::XmlStylesheetClear)),
                    W::LocalGet(0),
                    cast(class),
                    NONE,
                    store(class, settings::PARAMETERS),
                ]);
            }
            Self::Located(cause) => {
                set(class, exceptions::DETAIL_FIELD, 0, 1, code);
                set(class, errors::LOCATOR, 0, 2, code);
                if cause {
                    set(class, exceptions::CAUSE_FIELD, 0, 3, code);
                }
            }
            Self::FactoryCause(message) => {
                set(class, exceptions::CAUSE_FIELD, 0, 1, code);
                if message {
                    set(class, exceptions::DETAIL_FIELD, 0, 2, code);
                } else {
                    code.extend([
                        W::LocalGet(0),
                        cast(class),
                        W::LocalGet(1),
                        W::Call(linker.object_to_string()?),
                        store(class, exceptions::DETAIL_FIELD),
                    ]);
                }
            }
            Self::FactoryMessage => {
                // The two-argument constructor can supply a null detail. In that
                // case JAXP queries the nested exception on each getMessage().
                field(class, exceptions::DETAIL_FIELD, 0, code);
                code.extend([W::LocalTee(1), W::RefIsNull, W::If(BlockType::Empty)]);
                field(class, exceptions::CAUSE_FIELD, 0, code);
                code.extend([
                    W::LocalTee(1),
                    W::RefIsNull,
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                    W::LocalGet(1),
                    W::Call(virtual_call(
                        Builtin::Throwable,
                        "getMessage",
                        GET_STRING,
                        linker,
                    )?),
                    W::LocalSet(1),
                    W::End,
                    W::End,
                    W::LocalGet(1),
                ]);
                return Ok(vec![PAYLOAD]);
            }
            Self::Location(message) => return errors::location(class, message, linker, code),
            Self::Forward(method) => errors::forward(class, method, linker, code)?,
            Self::Abstract => code.push(W::Unreachable),
            Self::Constructor => {}
            Self::FileId => sources::file_id(class, linker, code)?,
            Self::Empty => return sources::empty(class, owner, linker, code),
            Self::SaxInit => {
                set(class, 0, 0, 1, code);
                set(class, 1, 0, 2, code);
            }
            Self::SaxId(change) => return sources::sax_id(class, change, linker, code),
            Self::SaxConvert => sources::convert(linker, code)?,
            Self::StaxInit(event) => return sources::stax(class, owner, event, linker, code),
            Self::ImmutableId => throw(Builtin::UnsupportedOperationException, linker, code),
            Self::Factory(named) => {
                if named == 2 {
                    super::nonnull_with(0, FACTORY_ERROR, linker, code);
                    code.extend([
                        W::LocalGet(0),
                        literal(
                            "com.sun.org.apache.xalan.internal.xsltc.trax.TransformerFactoryImpl",
                            linker,
                        ),
                        W::Call(linker.string_equals()),
                        W::I32Eqz,
                    ]);
                    reject(FACTORY_ERROR, linker, code);
                }
                return access::factory(class, named, linker, code);
            }
            Self::NewTransformer => {
                code.push(W::Call(linker.import(Import::XmlOptionsNew)));
                field(class, 0, 0, code);
                field(class, 1, 0, code);
                code.extend([
                    NONE,
                    NONE,
                    NO_HANDLE,
                    W::StructNew(instance(TransformerImpl, linker)),
                ]);
            }
            Self::CompileSheet(templates) => return stylesheet(class, templates, linker, code),
            Self::Instantiate(properties) => {
                field(class, 0, 0, code);
                code.extend([
                    W::RefAsNonNull,
                    W::Call(linker.import(Import::XmlStylesheetInstance)),
                    W::LocalSet(1),
                ]);
                transformer(class, 1, 1, linker, code);
                if properties {
                    code.push(W::Call(virtual_call(
                        Builtin::Document(Transformer),
                        "getOutputProperties",
                        "()Ljava/util/Properties;",
                        linker,
                    )?));
                }
                return Ok(vec![EXTERN]);
            }
            Self::Handler(kind) => handlers::create(kind, linker, code)?,
            Self::Finish(compile) => handlers::finish(class, compile, linker, code)?,
            Self::FilterParse => handlers::parse(class, linker, code)?,
            Self::Stylesheet => throw(CONFIGURATION, linker, code),
            Self::Get(index) => field(class, index, 0, code),
            Self::Set(index, non_null) => {
                if non_null {
                    nonnull(1, linker, code);
                }
                set(class, index, 0, 1, code);
            }
            Self::SystemId(set_id) => {
                let index = system_id(owner);
                if set_id {
                    set(class, index, 0, 1, code);
                } else {
                    field(class, index, 0, code);
                }
            }
            Self::SimpleInit(index, assign) => {
                if assign {
                    set(class, index, 0, 1, code);
                }
            }
            Self::SourceInit(index, system) => {
                set(class, index, 0, 1, code);
                if system {
                    set(class, system_id(owner), 0, 2, code);
                }
            }
            Self::DomResultInit(arguments, system) => {
                if arguments == 0 {
                    return Ok(vec![]);
                }
                if arguments == 2 {
                    check_sibling(1, 2, 4 + u32::from(system) - 1, linker, code)?;
                    set(class, 1, 0, 2, code);
                }
                set(class, 0, 0, 1, code);
                if system {
                    set(class, SYSTEM_ID, 0, u32::from(arguments) + 1, code);
                }
                if arguments == 2 {
                    return Ok(vec![PAYLOAD]);
                }
            }
            Self::DomResultSet(sibling) => {
                let index = if sibling { 1 } else { 0 };
                field(class, 1 - index, 0, code);
                code.push(W::LocalSet(2));
                check_sibling(
                    if sibling { 2 } else { 1 },
                    if sibling { 1 } else { 2 },
                    3,
                    linker,
                    code,
                )?;
                set(class, index, 0, 1, code);
                return Ok(vec![PAYLOAD, PAYLOAD]);
            }
            Self::GetProperty => {
                nonnull(1, linker, code);
                handle(class, 0, code);
                chars(1, false, linker, code)?;
                template("[C", linker, code)?;
                code.extend([
                    W::Call(linker.import(Import::XmlOptionsGet)),
                    W::LocalSet(2),
                ]);
                reject(ARGUMENT, linker, code);
                wrap_string(2, linker, code);
                return Ok(vec![PAYLOAD]);
            }
            Self::SetProperty => {
                nonnull(1, linker, code);
                nonnull(2, linker, code);
                handle(class, 0, code);
                chars(1, false, linker, code)?;
                chars(2, false, linker, code)?;
                code.push(W::Call(linker.import(Import::XmlOptionsSet)));
                reject(ARGUMENT, linker, code);
                settings::remember(class, 3, settings::EXPLICIT, linker, code)?;
                return Ok(vec![PAYLOAD]);
            }
            Self::Reset => {
                code.extend([W::LocalGet(0), cast(class)]);
                field(class, SHEET, 0, code);
                code.extend([
                    W::I32Const(1),
                    W::Call(linker.import(Import::XmlStylesheetOptions)),
                    store(class, OPTIONS),
                ]);
                for index in [RESOLVER, LISTENER, settings::EXPLICIT, settings::PARAMETERS] {
                    code.extend([W::LocalGet(0), cast(class), NONE, store(class, index)]);
                }
            }
            Self::Feature(set_feature) => feature(class, set_feature, linker, code),
            Self::Run => return transform(class, linker, code),
            Self::ParseInput(source) => return parse_input(class, source, !source, linker, code),
            Self::Metadata(key, change) => return metadata(key, change, linker, code),
            Self::Standalone(change) => {
                dom_handle(0, linker, code);
                code.extend([
                    if change {
                        W::LocalGet(1)
                    } else {
                        W::I32Const(-1)
                    },
                    W::Call(linker.import(Import::XmlStandalone)),
                ]);
                if change {
                    code.push(W::Drop);
                }
            }
            Self::Listener(change) | Self::Resolver(change) => {
                let base = if owner == TransformFactory {
                    0
                } else {
                    RESOLVER
                };
                let listener = matches!(self, Self::Listener(_));
                let index = base + u32::from(listener);
                if change {
                    if listener {
                        super::nonnull_with(1, ARGUMENT, linker, code);
                    }
                    set(class, index, 0, 1, code);
                } else {
                    field(class, index, 0, code);
                }
            }
        }
        Ok(vec![])
    }
}

pub(super) fn literal<R: Read + Seek>(value: &str, linker: &mut Linker<R>) -> W<'static> {
    W::Call(
        linker
            .string_literal(&value.encode_utf16().collect::<Vec<_>>())
            .1,
    )
}

fn system_id(owner: Class) -> u32 {
    if owner == DomSource { 1 } else { SYSTEM_ID }
}

fn set(class: u32, index: u32, receiver: u32, parameter: u32, code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalGet(receiver),
        cast(class),
        W::LocalGet(parameter),
        store(class, index),
    ]);
}

fn check_sibling<R: Read + Seek>(
    node: u32,
    sibling: u32,
    cursor: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.extend([
        W::LocalGet(sibling),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::Else,
        W::LocalGet(node),
        W::RefIsNull,
    ]);
    reject(ARGUMENT, linker, code);
    let parent = virtual_call(Builtin::Document(Node), "getParentNode", GET_NODE, linker)?;
    code.extend([
        W::LocalGet(sibling),
        W::LocalSet(cursor),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(cursor),
        W::Call(parent),
        W::LocalTee(cursor),
        W::RefIsNull,
    ]);
    reject(ARGUMENT, linker, code);
    code.extend([
        W::LocalGet(cursor),
        W::LocalGet(node),
        W::RefEq,
        W::BrIf(1),
        W::Br(0),
        W::End,
        W::End,
        W::End,
    ]);
    Ok(())
}

pub(super) fn chars<R: Read + Seek>(
    local: u32,
    nullable: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let chars = linker.classes.load("[C")?;
    if nullable {
        code.extend([
            W::LocalGet(local),
            W::RefIsNull,
            W::If(BlockType::Result(ValType::Ref(RefType {
                nullable: true,
                heap_type: HeapType::Concrete(chars),
            }))),
            NONE,
            W::Else,
        ]);
    }
    code.extend(standard::text(local, linker.runtime_string(), chars));
    if nullable {
        code.push(W::End);
    }
    Ok(())
}

pub(super) fn wrap_string<R: Read + Seek>(local: u32, linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalGet(local),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        NONE,
        W::Else,
        W::LocalGet(local),
        W::StructNew(linker.runtime_string()),
        W::End,
    ]);
}

fn dom_handle<R: Read + Seek>(node: u32, linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    let implementation = linker.classes.load_builtin(Builtin::Document(NodeImpl));
    code.extend([
        W::LocalGet(node),
        W::RefTestNonNull(HeapType::Concrete(implementation)),
        W::I32Eqz,
    ]);
    reject(TRANSFORM, linker, code);
    handle(implementation, node, code);
}

fn optional_node<R: Read + Seek>(node: u32, linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalGet(node),
        W::RefIsNull,
        W::If(BlockType::Result(EXTERN)),
        NO_HANDLE,
        W::Else,
    ]);
    dom_handle(node, linker, code);
    code.push(W::End);
}

fn metadata<R: Read + Seek>(
    key: i32,
    change: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    dom_handle(0, linker, code);
    code.push(W::I32Const(key));
    if change {
        chars(1, true, linker, code)?;
        code.extend([
            W::Call(linker.import(Import::XmlMetadataSet)),
            W::If(BlockType::Empty),
        ]);
        dom::throw_dom([W::I32Const(doc::DOM_NOT_SUPPORTED_ERR)], linker, code);
        code.push(W::End);
        Ok(vec![])
    } else {
        template("[C", linker, code)?;
        code.extend([
            W::Call(linker.import(Import::XmlMetadataGet)),
            W::LocalSet(1),
        ]);
        wrap_string(1, linker, code);
        Ok(vec![PAYLOAD])
    }
}

fn feature<R: Read + Seek>(
    class: u32,
    set_feature: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    nonnull(1, linker, code);
    let equals = linker.string_equals();
    code.extend([
        W::LocalGet(1),
        literal(SECURE_PROCESSING, linker),
        W::Call(equals),
    ]);
    if set_feature {
        code.push(W::I32Eqz);
        reject(CONFIGURATION, linker, code);
        set(class, 2, 0, 2, code);
        access::secure(class, linker, code);
    } else {
        code.push(W::If(BlockType::Result(ValType::I32)));
        field(class, 2, 0, code);
        code.push(W::Else);
        for (index, name) in [
            "http://javax.xml.transform.sax.SAXSource/feature",
            "http://javax.xml.transform.sax.SAXResult/feature",
            "http://javax.xml.transform.dom.DOMSource/feature",
            "http://javax.xml.transform.dom.DOMResult/feature",
            "http://javax.xml.transform.stream.StreamSource/feature",
            "http://javax.xml.transform.stream.StreamResult/feature",
        ]
        .into_iter()
        .enumerate()
        {
            code.extend([W::LocalGet(1), literal(name, linker), W::Call(equals)]);
            if index != 0 {
                code.push(W::I32Or);
            }
        }
        code.push(W::End);
    }
}

pub(super) fn read_source<R: Read + Seek>(
    source: u32,
    class: u32,
    input: u32,
    scratch: u32,
    required: bool,
    error: Builtin,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    field(class, CHAR_STREAM, source, code);
    code.extend([
        W::LocalTee(input),
        W::RefIsNull,
        W::If(BlockType::Result(EXTERN)),
    ]);
    field(class, BYTE_STREAM, source, code);
    code.extend([
        W::LocalTee(input),
        W::RefIsNull,
        W::If(BlockType::Result(EXTERN)),
    ]);
    field(class, SYSTEM_ID, source, code);
    code.extend([
        W::LocalTee(scratch),
        W::RefIsNull,
        W::If(BlockType::Result(EXTERN)),
    ]);
    if required {
        throw(error, linker, code);
    } else {
        code.push(NO_HANDLE);
    }
    code.push(W::Else);
    system::read(class, input, scratch, linker, code)?;
    code.extend([W::End, W::Else]);
    read_stream(input, scratch, false, linker, code)?;
    code.extend([W::End, W::Else]);
    read_stream(input, scratch, true, linker, code)?;
    code.push(W::End);
    Ok(())
}

pub(super) fn parse_input<R: Read + Seek>(
    class: u32,
    input_source: bool,
    with_uri: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let input = if with_uri { 3 } else { 2 };
    let scratch = input + 1;
    let buffer = input + 4;
    let encoding = input + 5;
    let uri = input + 6;
    let resolver = input + 7;
    let error = input + 8;
    let source = instance(InputSource, linker);
    if input_source {
        nonnull(1, linker, code);
        read_source(1, source, input, scratch, true, SAX, linker, code)?;
        field(source, ENCODING, 1, code);
        code.push(W::LocalSet(encoding));
        field(source, SYSTEM_ID, 1, code);
        code.push(W::LocalSet(uri));
    } else {
        if with_uri {
            nonnull(1, linker, code);
            code.extend([W::LocalGet(2), W::LocalSet(uri)]);
        }
        read_stream(1, scratch, false, linker, code)?;
    }
    code.push(W::LocalSet(buffer));
    field(class, 1, 0, code);
    code.extend([W::LocalTee(resolver), W::RefIsNull, W::If(BlockType::Empty)]);
    let context = instance(SaxContext, linker);
    let mut callback = |name: &str, descriptor: &str| {
        linker.call(
            context,
            &super::MethodRef {
                class: SaxContext.name().into(),
                name: name.into(),
                descriptor: descriptor.into(),
            },
            false,
        )
    };
    let resolve = callback("resolve", super::sax::GUEST_RESOLVE)?;
    let read = callback("read", super::sax::GUEST_READ)?;
    for supplied in [false, true] {
        if supplied {
            code.push(W::Else);
        }
        code.extend([W::LocalGet(buffer), W::RefAsNonNull]);
        field(class, 0, 0, code);
        field(class, 2, 0, code);
        code.extend([
            W::RefIsNull,
            W::I32Eqz,
            W::I32Const(doc::PARSE_SCHEMA_LOCATIONS),
            W::I32Mul,
            W::I32Or,
        ]);
        chars(encoding, true, linker, code)?;
        chars(uri, true, linker, code)?;
        if supplied {
            code.extend([
                W::LocalGet(resolver),
                W::StructNewDefault(context),
                W::RefFunc(resolve),
                W::RefFunc(read),
                W::I32Const(4096),
                W::ArrayNewDefault(linker.classes.load("[B")?),
                W::I32Const(4096),
                W::ArrayNewDefault(linker.classes.load("[C")?),
                W::Call(linker.import(Import::XmlParseResolver)),
                W::LocalTee(error),
                W::RefIsNull,
                W::I32Eqz,
                W::If(BlockType::Empty),
                W::LocalGet(error),
                W::Throw(exceptions::TAG),
                W::End,
            ]);
        } else {
            code.push(W::Call(linker.import(Import::XmlParseInput)));
        }
        code.extend([W::LocalSet(buffer), W::I32Eqz]);
        reject(SAX, linker, code);
    }
    code.push(W::End);
    field(class, 2, 0, code);
    code.extend([
        W::LocalTee(resolver),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(buffer),
        W::RefAsNonNull,
    ]);
    field(instance(SchemaImpl, linker), 0, resolver, code);
    code.push(W::RefAsNonNull);
    // Reuse the encoding local once the input has been decoded.
    if input_source {
        field(source, PUBLIC_ID, 1, code);
    } else {
        code.push(NONE);
    }
    code.push(W::LocalSet(encoding));
    super::validation::check(
        class,
        true,
        input + 2,
        input + 3,
        input + 9,
        (encoding, uri),
        linker,
        code,
    )?;
    code.extend([W::End, W::LocalGet(buffer)]);
    dom::new_document(linker, code)?;
    Ok(vec![
        PAYLOAD,
        PAYLOAD,
        EXTERN,
        ValType::I32,
        EXTERN,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        ValType::I32,
    ])
}

// The SAX read bridge consumes the selected stream in slot 2. The other
// fields carry encoding, returned system ID and stream kind for each request.
pub(super) fn resolve_entity<R: Read + Seek>(
    context: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let (resolver, public, base, system, absolute) = (1, 2, 3, 4, 5);
    let (name, resolved, value) = (6, 7, 8);
    exceptions::open_catch(code);
    code.push(W::LocalGet(resolver));
    let resolver2 = linker
        .classes
        .load_builtin(Builtin::Document(SaxEntityResolver2));
    linker.type_test(resolver2, code);
    code.extend([
        W::If(BlockType::Result(PAYLOAD)),
        // A null absolute URI identifies a request for an optional
        // external subset. The name argument carries the root name.
        W::LocalGet(absolute),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        W::LocalGet(resolver),
    ]);
    wrap_string(name, linker, code);
    wrap_string(base, linker, code);
    code.extend([
        W::Call(virtual_call(
            Builtin::Document(SaxEntityResolver2),
            "getExternalSubset",
            super::sax::RESOLVE_ENTITY,
            linker,
        )?),
        W::Else,
        W::LocalGet(resolver),
    ]);
    for arg in [name, public, base, system] {
        wrap_string(arg, linker, code);
    }
    code.extend([
        W::Call(virtual_call(
            Builtin::Document(SaxEntityResolver2),
            "resolveEntity",
            super::sax::RESOLVE_ENTITY2,
            linker,
        )?),
        W::End,
        W::Else,
        W::LocalGet(absolute),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        NONE,
        W::Else,
        W::LocalGet(resolver),
    ]);
    wrap_string(public, linker, code);
    wrap_string(absolute, linker, code);
    code.extend([
        W::Call(virtual_call(
            Builtin::Document(SaxEntityResolver),
            "resolveEntity",
            super::sax::RESOLVE_ENTITY,
            linker,
        )?),
        W::End,
        W::End,
        W::LocalTee(resolved),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(0),
        cast(context),
        W::I32Const(0),
        store(context, 3),
        NONE,
        W::Return,
        W::End,
    ]);
    let source = Builtin::Document(InputSource);
    for (slot, name) in [(0, "getEncoding"), (1, "getSystemId"), (4, "getPublicId")] {
        code.extend([
            W::LocalGet(resolved),
            W::Call(virtual_call(source, name, GET_STRING, linker)?),
            W::LocalSet(value),
            W::LocalGet(0),
            cast(context),
        ]);
        chars(value, true, linker, code)?;
        code.push(store(context, slot));
    }
    for (mode, name, sig) in [
        (1, "getCharacterStream", "()Ljava/io/Reader;"),
        (2, "getByteStream", "()Ljava/io/InputStream;"),
    ] {
        code.extend([
            W::LocalGet(resolved),
            W::Call(virtual_call(source, name, sig, linker)?),
            W::LocalTee(value),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
        ]);
        set(context, 2, 0, value, code);
        code.extend([
            W::LocalGet(0),
            cast(context),
            W::I32Const(mode),
            store(context, 3),
            NONE,
            W::Return,
            W::End,
        ]);
    }
    throw(SAX, linker, code);
    exceptions::close_catch(code);
    Ok(vec![PAYLOAD, PAYLOAD])
}

fn associated<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    source_tree::<8, 9, _>(None, CONFIGURATION, linker, code)?;
    code.extend([
        W::LocalGet(8), W::RefIsNull, W::If(BlockType::Empty), NONE, W::Return, W::End,
        W::LocalGet(8), W::RefAsNonNull, W::LocalGet(1),
        W::Call(virtual_call(Builtin::Document(TransformSource), "getSystemId", GET_STRING, linker)?),
        W::LocalSet(5),
    ]);
    for local in [5, 2, 3, 4] {
        chars(local, true, linker, code)?;
    }
    template("[C", linker, code)?;
    code.extend([
        W::Call(linker.import(Import::XmlAssociatedStylesheet)),
        W::LocalTee(5), W::RefIsNull, W::If(BlockType::Empty), NONE, W::Return, W::End,
        NONE, NONE,
    ]);
    wrap_string(5, linker, code);
    code.extend([NONE, NONE, W::StructNew(instance(StreamSource, linker))]);
    Ok(stax::locals(5, vec![PAYLOAD, PAYLOAD, PAYLOAD, EXTERN, ValType::I32]))
}

// Source and scratch locals have the same layout in transform and newTransformer.
fn source_tree<const SOURCE: u32, const MODE: u32, R: Read + Seek>(
    transformer_class: Option<u32>,
    error: Builtin,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {

    const OBJECT: u32 = 5;
    const INPUT: u32 = 6;
    const SCRATCH: u32 = 7;
    let dom_source = instance(DomSource, linker);
    let stream_source = instance(StreamSource, linker);
    let stax_source = instance(StaxSource, linker);
    code.extend([
        W::LocalGet(1),
        W::RefTestNonNull(HeapType::Concrete(stax_source)),
        W::If(BlockType::Empty),
    ]);
    stax::read(stax_source, linker, code)?;
    code.extend([W::LocalSet(SOURCE), W::Else]);
    nonnull(1, linker, code);
    code.extend([
        W::LocalGet(1),
        W::RefTestNonNull(HeapType::Concrete(dom_source)),
        W::If(BlockType::Result(EXTERN)),
    ]);
    code.extend([W::I32Const(2), W::LocalSet(MODE)]);
    field(dom_source, 0, 1, code);
    code.push(W::LocalSet(OBJECT));
    optional_node(OBJECT, linker, code);
    code.push(W::Else);
    let sax_source = instance(SaxSource, linker);
    code.extend([
        W::LocalGet(1),
        W::RefTestNonNull(HeapType::Concrete(sax_source)),
        W::If(BlockType::Result(EXTERN)),
    ]);
    field(sax_source, 0, 1, code);
    code.extend([
        W::LocalTee(INPUT),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    field(sax_source, 1, 1, code);
    code.push(W::LocalSet(OBJECT));
    super::validation::reader::transform(INPUT, OBJECT, SCRATCH, SOURCE, error, linker, code)?;
    // Complete the outer DOM/stream choice directly with the reader's tree.
    code.extend([W::Br(2), W::End]);
    field(sax_source, 1, 1, code);
    code.extend([
        W::LocalTee(OBJECT),
        W::RefIsNull,
        W::If(BlockType::Result(EXTERN)),
        NO_HANDLE,
        W::Else,
    ]);
    read_source(
        OBJECT,
        instance(InputSource, linker),
        INPUT,
        SCRATCH,
        false,
        error,
        linker,
        code,
    )?;
    code.extend([W::End, W::Else]);
    code.extend([
        W::LocalGet(1),
        W::RefTestNonNull(HeapType::Concrete(stream_source)),
        W::I32Eqz,
    ]);
    reject(error, linker, code);
    read_source(1, stream_source, INPUT, SCRATCH, false, error, linker, code)?;
    code.push(W::End);
    code.extend([
        W::LocalTee(SOURCE),
        W::RefIsNull,
        W::If(BlockType::Result(EXTERN)),
        NO_HANDLE,
        W::Else,
        W::LocalGet(SOURCE),
        W::RefAsNonNull,
        W::I32Const(doc::PARSE_NAMESPACES),
    ]);
    if let Some(class) = transformer_class {
        // Identity transforms and DOMSource retain DOM attribute order.
        field(class, SHEET, 0, code);
        code.extend([
            W::RefIsNull,
            W::I32Eqz,
            W::I32Const(doc::PARSE_XSLT_STREAM),
            W::I32Mul,
            W::I32Or,
        ]);
    }
    code.extend([
        NONE,
        W::LocalGet(1),
        W::Call(virtual_call(
            Builtin::Document(TransformSource),
            "getSystemId",
            GET_STRING,
            linker,
        )?),
        W::LocalSet(OBJECT),
    ]);
    chars(OBJECT, true, linker, code)?;
    code.extend([
        W::Call(linker.import(Import::XmlParseInput)),
        W::LocalSet(SOURCE),
        W::I32Eqz,
    ]);
    reject(error, linker, code);
    code.extend([W::LocalGet(SOURCE), W::End, W::End, W::LocalSet(SOURCE)]);
    code.push(W::End);
    Ok(())
}

fn transformer<R: Read + Seek>(
    class: u32,
    local: u32,
    offset: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.extend([
        W::LocalGet(local),
        W::I32Const(0),
        W::Call(linker.import(Import::XmlStylesheetOptions)),
    ]);
    field(class, offset, 0, code);
    field(class, offset + 1, 0, code);
    code.extend([
        NONE,
        NONE,
        W::LocalGet(local),
        W::StructNew(instance(TransformerImpl, linker)),
    ]);
}

fn stylesheet<R: Read + Seek>(
    class: u32,
    templates: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const SOURCE: u32 = 3;
    source_tree::<3, 4, _>(None, CONFIGURATION, linker, code)?;
    code.extend([W::LocalGet(SOURCE), W::RefIsNull]);
    reject(CONFIGURATION, linker, code);
    access::compile(class, linker, code)?;
    if templates {
        code.push(W::LocalGet(SOURCE));
        // OpenJDK 8 retains the factory resolver for compilation only
        // when creating a reusable Templates object.
        if linker.classes.target_release() == 8 {
            code.push(NONE);
        } else {
            field(class, 0, 0, code);
        }
        field(class, 1, 0, code);
        code.push(W::StructNew(instance(TemplatesImpl, linker)));
    } else {
        transformer(class, SOURCE, 0, linker, code);
    }
    Ok(stax::locals(2, vec![
        PAYLOAD,
        EXTERN,
        ValType::I32,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        EXTERN,
        ValType::I32,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        EXTERN,
        ValType::I32,
        ValType::I32,
        ValType::I32,
        EXTERN,
        PAYLOAD,
        PAYLOAD,
    ]))
}

fn transform<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const SOURCE: u32 = 3;
    const MODE: u32 = 4;
    const OBJECT: u32 = 5;
    const TARGET: u32 = 10;
    const OUTPUT: u32 = 11;
    const FAILURE: u32 = 12;
    const CREATED: u32 = 13;

    system::check_http_result(false, TARGET, linker, code)?;
    exceptions::open_catch(code);
    nonnull(1, linker, code);
    nonnull(2, linker, code);
    field(class, SHEET, 0, code);
    code.extend([W::RefIsNull, W::If(BlockType::Empty)]);
    stax_copy::emit(class, linker, code)?;
    handlers::identity(linker, code)?;
    code.push(W::End);
    source_tree::<3, 4, _>(Some(class), TRANSFORM, linker, code)?;
    field(class, SHEET, 0, code);
    code.extend([
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(SOURCE),
        W::RefIsNull,
    ]);
    reject(TRANSFORM, linker, code);
    access::evaluate(class, linker, code)?;
    reject(TRANSFORM, linker, code);
    code.extend([W::I32Const(0), W::LocalSet(MODE), W::End]);
    let stax_result = instance(StaxResult, linker);
    code.extend([
        W::LocalGet(2),
        W::RefTestNonNull(HeapType::Concrete(stax_result)),
        W::If(BlockType::Empty),
    ]);
    stax_output(class, SOURCE, OBJECT, OUTPUT, linker, code)?;
    code.extend([W::Return, W::End]);
    let sax_result = instance(SaxResult, linker);
    code.extend([
        W::LocalGet(2),
        W::RefTestNonNull(HeapType::Concrete(sax_result)),
        W::If(BlockType::Empty),
    ]);
    sax_output(
        class,
        Some(MODE),
        SOURCE,
        TARGET,
        OBJECT,
        OUTPUT,
        linker,
        code,
    )?;
    code.extend([W::Return, W::End]);
    let dom_result = instance(DomResult, linker);
    let stream_result = instance(StreamResult, linker);
    code.extend([
        W::LocalGet(2),
        W::RefTestNonNull(HeapType::Concrete(dom_result)),
        W::If(BlockType::Empty),
    ]);
    dom_output(false, SOURCE, TARGET, OBJECT, CREATED, linker, code)?;
    code.push(W::Else);
    code.extend([
        W::LocalGet(2),
        W::RefTestNonNull(HeapType::Concrete(stream_result)),
        W::I32Eqz,
    ]);
    reject(TRANSFORM, linker, code);
    stream_output(Some(class), SOURCE, TARGET, MODE, OUTPUT, linker, code)?;
    code.extend([W::End, W::Return]);
    exceptions::close_catch(code);
    code.push(W::LocalTee(FAILURE));
    let io = linker.classes.load_builtin(Builtin::IOException);
    linker.type_test(io, code);
    code.push(W::If(BlockType::Empty));
    let class_error = linker.exception(TRANSFORM);
    code.extend([
        W::LocalGet(FAILURE),
        NONE,
        W::LocalGet(FAILURE),
        W::Call(linker.object_to_string()?),
        W::I32Const(exceptions::CAUSE_LOCKED),
        NONE,
        NONE,
        W::StructNew(class_error),
    ]);
    code.extend([W::LocalSet(FAILURE), W::End]);
    code.push(W::LocalGet(FAILURE));
    let transformer_error = linker.classes.load_builtin(TRANSFORM);
    linker.type_test(transformer_error, code);
    code.push(W::If(BlockType::Empty));
    field(class, LISTENER, 0, code);
    code.extend([
        W::LocalTee(OBJECT),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(OBJECT),
        W::LocalGet(FAILURE),
    ]);
    code.push(W::Call(virtual_call(
        Builtin::Document(TransformErrorListener),
        "fatalError",
        "(Ljavax/xml/transform/TransformerException;)V",
        linker,
    )?));
    code.extend([
        W::End,
        W::End,
        W::LocalGet(FAILURE),
        W::Throw(exceptions::TAG),
    ]);
    Ok(stax::locals(3, vec![
        EXTERN,
        ValType::I32,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        EXTERN,
        ValType::I32,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        EXTERN,
        ValType::I32,
        ValType::I32,
        ValType::I32,
        EXTERN,
        PAYLOAD,
        PAYLOAD,
        EXTERN,
    ]))
}

fn result_reader<R: Read + Seek>(
    class: u32,
    mode: Option<u32>,
    source: u32,
    object: u32,
    output: u32,
    error: Builtin,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    // Feed serialized characters into the existing namespace-aware XML event readers.
    code.push(W::LocalGet(source));
    if let Some(mode) = mode {
        handle(class, 0, code);
        code.extend([W::LocalGet(mode), W::I32Const(1), W::I32Or]);
    } else {
        // Forward schema-defaulted attributes and text to the content handler.
        code.extend([
            W::Call(linker.import(Import::XmlOptionsNew)),
            W::I32Const(1),
        ]);
    }
    template("[C", linker, code)?;
    code.extend([
        W::Call(linker.import(Import::XmlWrite)),
        W::LocalTee(output),
        W::RefIsNull,
    ]);
    reject(error, linker, code);
    let reader = instance(StringReader, linker);
    let ctor = linker
        .construct(
            class,
            &crate::java::classfile::MethodRef {
                class: StringReader.name().into(),
                name: "<init>".into(),
                descriptor: SET_STRING.into(),
            },
            reader,
            reader,
        )?
        .expect("StringReader constructor");
    code.extend([
        W::StructNewDefault(reader),
        W::LocalTee(object),
        W::LocalGet(output),
        W::StructNew(linker.runtime_string()),
        W::Call(ctor),
    ]);
    Ok(())
}

pub(super) fn stax_output<R: Read + Seek>(
    class: u32,
    source: u32,
    object: u32,
    output: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    result_reader(class, None, source, object, output, SAX, linker, code)?;
    // The existing identity transformer selects the writer API from the
    // StAXResult. Reader and writer styles are independent.
    code.extend([
        W::Call(linker.import(Import::XmlOptionsNew)),
        NONE,
        NONE,
        NONE,
        NONE,
        NO_HANDLE,
        W::StructNew(instance(TransformerImpl, linker)),
        NONE,
        W::LocalGet(object),
        NONE,
        NONE,
        NONE,
        W::StructNew(instance(StreamSource, linker)),
        W::LocalGet(2),
        W::Call(virtual_call(
            Builtin::Document(Transformer),
            "transform",
            "(Ljavax/xml/transform/Source;Ljavax/xml/transform/Result;)V",
            linker,
        )?),
    ]);
    Ok(())
}

pub(super) fn sax_output<R: Read + Seek>(
    class: u32,
    mode: Option<u32>,
    source: u32,
    target: u32,
    object: u32,
    output: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let sax_result = instance(SaxResult, linker);
    let error = if mode.is_some() { TRANSFORM } else { SAX };
    field(sax_result, 0, 2, code);
    code.extend([W::LocalTee(target), W::RefIsNull]);
    if mode.is_some() {
        reject(error, linker, code);
    } else {
        // A SAXResult with no handler requests validation only.
        code.extend([W::If(BlockType::Empty), W::Return, W::End]);
    }
    result_reader(class, mode, source, object, output, error, linker, code)?;
    let namespaces = crate::wasm::archive_runtime::sax::NAMESPACES;
    code.extend([
        W::LocalGet(target),
        NONE,
        NONE,
        NONE,
        W::I32Const(namespaces),
        W::I32Const(0),
    ]);
    if mode.is_some() {
        field(sax_result, 1, 2, code);
    } else {
        code.push(NONE);
    }
    code.extend([
        W::I32Const(namespaces),
        NONE,
        NONE,
        NONE,
        W::StructNew(instance(SaxReaderImpl, linker)),
        NONE,
        W::LocalGet(object),
        NONE,
        NONE,
        NONE,
        W::StructNew(instance(InputSource, linker)),
        W::Call(virtual_call(
            Builtin::Document(SaxReader),
            "parse",
            "(Lorg/xml/sax/InputSource;)V",
            linker,
        )?),
    ]);
    Ok(())
}

pub(super) fn dom_output<R: Read + Seek>(
    validated: bool,
    source: u32,
    target: u32,
    object: u32,
    created: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let dom_result = instance(DomResult, linker);
    let (import, error) = if validated {
        (Import::XmlSchemaCopy, SAX)
    } else {
        (Import::XmlCopy, TRANSFORM)
    };
    field(dom_result, 0, 2, code);
    code.push(W::LocalSet(target));
    field(dom_result, 1, 2, code);
    code.push(W::LocalSet(object));
    code.push(W::LocalGet(source));
    optional_node(target, linker, code);
    optional_node(object, linker, code);
    code.extend([W::Call(linker.import(import)), W::LocalSet(created)]);
    reject(error, linker, code);
    code.extend([
        W::LocalGet(created),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(2),
        cast(dom_result),
        W::LocalGet(created),
    ]);
    dom::new_document(linker, code)?;
    code.extend([store(dom_result, 0), W::End]);
    Ok(())
}

// Both Transformer.transform and Validator.validate receive their Result
// in slot 2. A validator owns no Transformer and uses fresh output options.
pub(super) fn stream_output<R: Read + Seek>(
    class: Option<u32>,
    source: u32,
    target: u32,
    mode: u32,
    output: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let stream_result = instance(StreamResult, linker);
    field(stream_result, CHAR_STREAM, 2, code);
    code.extend([W::LocalTee(target), W::RefIsNull, W::If(BlockType::Empty)]);
    field(stream_result, BYTE_STREAM, 2, code);
    code.push(W::LocalSet(target));
    emit_output(class, source, target, mode, output, false, linker, code)?;
    code.push(W::Else);
    emit_output(class, source, target, mode, output, true, linker, code)?;
    code.push(W::End);
    Ok(())
}

fn emit_output<R: Read + Seek>(
    class: Option<u32>,
    source: u32,
    target: u32,
    mode: u32,
    output: u32,
    characters: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.push(W::LocalGet(source));
    if let Some(class) = class {
        handle(class, 0, code);
        code.push(W::LocalGet(mode));
    } else {
        code.push(W::Call(linker.import(Import::XmlOptionsNew)));
        code.push(W::I32Const(doc::WRITE_VALIDATOR));
    }
    if characters {
        code.extend([W::I32Const(1), W::I32Or]);
    }
    template(if characters { "[C" } else { "[B" }, linker, code)?;
    code.extend([
        W::Call(linker.import(Import::XmlWrite)),
        W::LocalTee(output),
        W::RefIsNull,
    ]);
    let error = if class.is_some() {
        TRANSFORM
    } else {
        Builtin::Document(SaxError)
    };
    reject(error, linker, code);
    if !characters {
        code.extend([W::LocalGet(target), W::RefIsNull, W::If(BlockType::Empty)]);
        system::write(
            instance(StreamResult, linker),
            target,
            output,
            error,
            linker,
            code,
        )?;
        code.push(W::Else);
    }
    code.extend([W::LocalGet(target), W::LocalGet(output)]);
    let (stream, descriptor) = if characters {
        code.push(W::StructNew(linker.runtime_string()));
        (
            Builtin::Writer(super::super::writers::Class::Writer),
            SET_STRING,
        )
    } else {
        (Builtin::OutputStream, "([B)V")
    };
    code.extend([
        W::Call(virtual_call(stream, "write", descriptor, linker)?),
        W::LocalGet(target),
        W::Call(virtual_call(stream, "flush", "()V", linker)?),
    ]);
    if !characters {
        code.push(W::End);
    }
    Ok(())
}
