//! JSON-P and JAXP entry points backed by native document handles.

pub(super) mod array_reader;
mod buffered_reader;
mod builders;
pub(super) mod dom;
pub(super) mod file_reader;
mod input_reader;
pub(super) use input_reader::synchronize as synchronize_stream;
pub(super) use input_reader::{channel_reader_buffer, synchronize};
mod filter_reader;
mod jaxp;
mod json_builder_factory;
mod json_document;
mod json_factory;
mod json_generator;
mod json_merge_patch;
mod json_numbers;
mod json_parser;
mod json_patch;
mod json_pointer;
mod json_provider;
mod json_references;
mod json_values;
mod json_map;
mod line_number_input;
mod line_number_reader;
mod object_io;
pub(super) mod pipe;
mod reader_defaults;
mod reader_values;
mod sax;
mod stax;
pub(super) mod stream_tokenizer;
pub(super) mod streams;
pub(super) mod string_buffer_input;
mod string_writer;
mod transform;
mod validation;

pub(super) use json_parser::EVENT_NAMES as PARSER_EVENTS;
pub(super) use json_patch::OPERATIONS as PATCH_OPERATIONS;
pub(super) use object_io::exceptions as object_io_exceptions;

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{AbstractHeapType, BlockType, HeapType, Instruction as W, RefType, ValType};

use crate::{
    java::classfile::{ABSTRACT, ENUM, FINAL, INTERFACE, MethodRef, PUBLIC, STATIC},
    wasm::archive_runtime::{Import, document as doc},
};

use super::{
    Body, enums,
    exceptions::{self, Builtin, PAYLOAD},
    link::Linker,
    standard,
};

const EXTERN: ValType = ValType::Ref(RefType::EXTERNREF);
pub(super) const READER_LOCK: u32 = 0;
pub(super) const READER_SKIP_BUFFER: u32 = 1;
pub(super) const READER_FIELDS: u32 = 2;
pub(super) const GENERATOR_PRETTY_PRINTING: &str =
    "jakarta.json.stream.JsonGenerator.prettyPrinting";
const STRING: &str = "()Ljava/lang/String;";
pub(super) const KEY_STRATEGIES: &[&str] = &["FIRST", "LAST", "NONE"];
pub(super) const JSON_PROVIDER_PROPERTY: &str = "jakarta.json.provider";
pub(super) const JSON_KEY_STRATEGY: &str = "jakarta.json.JsonConfig.keyStrategy";
const DOC_PARSE: &str = "(Ljava/io/InputStream;)Lorg/w3c/dom/Document;";
const GET_OBJECT: &str = "()Ljakarta/json/JsonObject;";
const GET_ARRAY: &str = "()Ljakarta/json/JsonArray;";
const GET_VALUE: &str = "()Ljakarta/json/JsonValue;";
const XML_NODE: &str = "()Lorg/w3c/dom/Node;";
const XML_ELEMENT: &str = "()Lorg/w3c/dom/Element;";
const TYPE: &str = "()Ljakarta/json/JsonValue$ValueType;";

pub(super) const TYPES: &[&str] = &[
    "ARRAY", "OBJECT", "STRING", "NUMBER", "TRUE", "FALSE", "NULL",
];
pub(super) const JSON_CONSTANTS: &[&str] = &[
    "NULL",
    "TRUE",
    "FALSE",
    "EMPTY_JSON_OBJECT",
    "EMPTY_JSON_ARRAY",
];

pub(super) fn json_constant_type(name: &str) -> Class {
    match name {
        "EMPTY_JSON_OBJECT" => Object,
        "EMPTY_JSON_ARRAY" => Array,
        _ => Value,
    }
}

pub(super) fn emit_json_constant<R: Read + Seek>(
    name: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let (kind, bits, class) = match name {
        "NULL" => (doc::JSON_NULL, 0, Literal),
        "TRUE" => (doc::JSON_BOOLEAN, 1, Literal),
        "FALSE" => (doc::JSON_BOOLEAN, 0, Literal),
        "EMPTY_JSON_OBJECT" => (doc::JSON_EMPTY_OBJECT, 0, ObjectImpl),
        "EMPTY_JSON_ARRAY" => (doc::JSON_EMPTY_ARRAY, 0, ArrayImpl),
        _ => unreachable!("JSON value constant"),
    };
    code.extend([
        W::I32Const(kind),
        W::I64Const(bits),
        W::RefNull(HeapType::Abstract {
            shared: false,
            ty: AbstractHeapType::Array,
        }),
        W::Call(linker.import(Import::JsonValueNew)),
    ]);
    if matches!(class, ObjectImpl | ArrayImpl) {
        code.push(W::RefNull(RefType::EQREF.heap_type));
    }
    code.push(W::StructNew(instance(class, linker)));
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Class {
    ByteArrayOutput,
    Externalizable,
    ObjectInput,
    ObjectOutput,
    DataInput,
    DataOutput,
    StringWriter,
    Charset,
    CharsetProvider,
    StandardCharsets,
    UnsupportedEncoding,
    MalformedByteSequence,
    SourceLocator,
    DomLocator,
    SaxSource,
    SaxResult,
    SaxTransformFactory,
    TransformerHandler,
    TemplatesHandler,
    StaxSource,
    StaxResult,
    SaxFilter,
    SaxFilterImpl,
    SaxXmlReaderFactory,
    XmlEventConsumer,
    XmlEventAllocator,
    StreamReaderDelegate,
    EventReaderDelegate,
    XmlEventWriter,
    XmlStreamWriter,
    SchemaFactory,
    SchemaFactoryLoader,
    SchemaFactoryConfigurationError,
    TypeInfoProvider,
    ValidatorHandler,
    ValidatorHandlerImpl,
    TypeInfoProviderImpl,
    SchemaOptions,
    SchemaFactoryImpl,
    Schema,
    SchemaImpl,
    Validator,
    ValidatorImpl,
    SchemaEventSink,
    TransformSink,
    TemplatesSink,
    TransformFilter,
    SchemaEntityResolver,
    TransformFactory,
    TransformFactoryImpl,
    Transformer,
    TransformerImpl,
    Templates,
    TemplatesImpl,
    TransformError,
    TransformConfigurationError,
    TransformFactoryError,
    TransformSource,
    TransformResult,
    DomSource,
    DomResult,
    StreamSource,
    StreamResult,
    OutputKeys,
    InputSource,
    UriResolver,
    TransformErrorListener,
    Json,
    JsonBackend,
    Reader,
    ReaderImpl,
    ReaderFactory,
    ReaderFactoryImpl,
    CharacterReader,
    FilterReader,
    PushbackReader,
    NullReader,
    SequenceReader,
    StringReader,
    CharArrayReader,
    InputStreamReader,
    FileReader,
    BufferedReader,
    LineNumberInputStream,
    LineNumberReader,
    PipedReader,
    StringBufferInputStream,
    PipedInputStream,
    PipedOutputStream,
    StreamTokenizer,
    BufferedReaderLines,
    Writer,
    WriterImpl,
    WriterFactory,
    WriterFactoryImpl,
    JsonWriterOutput,
    JsonConfig,
    JsonProvider,
    JsonProviderImpl,
    JsonBuilderFactory,
    BuilderFactoryImpl,
    JsonKeyStrategy,
    JsonNode,
    RetainedCell,
    ObjectBuilder,
    ObjectBuilderImpl,
    ArrayBuilder,
    ArrayBuilderImpl,
    Value,
    Structure,
    Object,
    Array,
    String,
    Number,
    ValueType,
    Pointer,
    PointerImpl,
    MergePatch,
    MergePatchImpl,
    Patch,
    PatchImpl,
    PatchBuilder,
    PatchBuilderImpl,
    PatchOperation,
    Generator,
    GeneratorImpl,
    GeneratorFactory,
    GeneratorFactoryImpl,
    JsonGenerationError,
    JsonParser,
    JsonParserImpl,
    JsonModelParser,
    ParserFactory,
    ParserFactoryImpl,
    JsonParserView,
    JsonParserEvent,
    JsonLocation,
    JsonLocationImpl,
    ObjectImpl,
    ArrayImpl,
    StringImpl,
    NumberImpl,
    Literal,
    JsonError,
    JsonParsingError,
    Factory,
    Builder,
    Document,
    Element,
    Node,
    NodeList,
    Attr,
    NamedNodeMap,
    DocumentImpl,
    ElementImpl,
    NodeImpl,
    NodeListImpl,
    AttrImpl,
    AttributeMapImpl,
    DocumentFragment,
    CharacterData,
    Text,
    CData,
    Comment,
    ProcessingInstruction,
    FragmentImpl,
    CharacterDataImpl,
    TextImpl,
    CDataImpl,
    CommentImpl,
    ProcessingInstructionImpl,
    ElementTraversal,
    DomException,
    DOMImplementation,
    DocumentType,
    Entity,
    Notation,
    EntityReference,
    EntityImpl,
    NotationImpl,
    EntityReferenceImpl,
    DocumentTypeImpl,
    EntityMapImpl,
    NotationMapImpl,
    DOMImplementationLS,
    LSInput,
    LSOutput,
    LSException,
    DocumentView,
    AbstractView,
    DocumentTraversal,
    NodeIterator,
    TreeWalker,
    NodeFilter,
    DocumentRange,
    Range,
    RangeException,
    DomProvider,
    DOMImplementationRegistry,
    DOMConfiguration,
    DOMError,
    DOMErrorHandler,
    DOMLocator,
    DOMStringList,
    NameList,
    TypeInfo,
    UserDataHandler,
    DomConfigImpl,
    DomTypeImpl,
    DomUserData,
    DOMImplementationList,
    DOMImplementationSource,
    DocumentEvent,
    Event,
    EventListener,
    EventTarget,
    EventException,
    MutationEvent,
    UIEvent,
    MouseEvent,
    LSParser,
    LSLoadEvent,
    LSProgressEvent,
    LSResourceResolver,
    LSSerializer,
    LSParserFilter,
    LSSerializerFilter,
    EventImpl,
    MutationImpl,
    ListenerEntry,
    ProviderList,
    ParserLSImpl,
    SerializerLSImpl,
    InputImpl,
    OutputImpl,
    IteratorImpl,
    WalkerImpl,
    RangeImpl,
    SaxError,
    SaxParsingError,
    SaxNotRecognized,
    SaxNotSupported,
    SaxFactory,
    SaxFactoryImpl,
    SaxParser,
    SaxParserImpl,
    SaxAttributeList,
    SaxDocumentHandler,
    SaxHandlerBase,
    SaxLegacyParser,
    SaxParserFactory,
    SaxParserAdapter,
    SaxXmlReaderAdapter,
    SaxLegacyAttributes,
    SaxReader,
    SaxReaderImpl,
    SaxContentHandler,
    SaxErrorHandler,
    SaxDtdHandler,
    SaxEntityResolver,
    SaxDefaultHandler,
    SaxLexicalHandler,
    SaxDeclHandler,
    SaxEntityResolver2,
    SaxDefaultHandler2,
    SaxAttributes2,
    SaxAttributes2Impl,
    SaxLocator2,
    SaxLocator2Impl,
    SaxAttributes,
    SaxAttributesImpl,
    SaxLocator,
    SaxLocatorImpl,
    SaxHelperAttributes,
    SaxHelperAttributeList,
    SaxHelperLocator,
    SaxNamespaceSupport,
    SaxContext,
    XmlEventReader,
    XmlEventReaderImpl,
    XmlEvent,
    XmlEventImpl,
    XmlStartDocument,
    XmlStartDocumentImpl,
    XmlEndDocument,
    XmlEndDocumentImpl,
    XmlStartElement,
    XmlStartElementImpl,
    XmlEndElement,
    XmlEndElementImpl,
    XmlCharacters,
    XmlCharactersImpl,
    XmlComment,
    XmlCommentImpl,
    XmlProcessingInstruction,
    XmlProcessingInstructionImpl,
    XmlAttribute,
    XmlAttributeImpl,
    XmlNamespace,
    XmlNamespaceImpl,
    XmlEntityReference,
    XmlEntityDeclaration,
    XmlNotationDeclaration,
    XmlDTD,
    XmlStreamFilter,
    XmlEventFilter,
    XmlReporter,
    XmlResolver,
    XmlFactoryError,
    FilteredCursor,
    FilteredEvents,
    XmlEventFactory,
    XmlEventFactoryImpl,
    XmlEntityReferenceImpl,
    XmlDTDImpl,
    XmlOutputFactory,
    XmlOutputFactoryImpl,
    XmlStreamWriterImpl,
    XmlEventWriterImpl,
    XmlInputFactory,
    XmlInputFactoryImpl,
    XmlStreamConstants,
    XmlStreamReader,
    XmlStreamReaderImpl,
    XmlStreamError,
    XmlInternalStreamError,
    XmlLocation,
    XmlLocationImpl,
    ParserConfigError,
    ParserFactoryError,
    XmlConstants,
    XmlQualifiedName,
    XmlNamespaceContext,
    XmlNamespaceContextImpl,
}

use Class::*;

impl Class {
    pub const ALL: &[Self] = &[
        ByteArrayOutput,
        Externalizable,
        ObjectInput,
        ObjectOutput,
        DataInput,
        DataOutput,
        StringWriter,
        Charset,
        CharsetProvider,
        StandardCharsets,
        UnsupportedEncoding,
        MalformedByteSequence,
        SourceLocator,
        DomLocator,
        SaxSource,
        SaxResult,
        SaxTransformFactory,
        TransformerHandler,
        TemplatesHandler,
        StaxSource,
        StaxResult,
        SaxFilter,
        SaxFilterImpl,
        SaxXmlReaderFactory,
        XmlEventConsumer,
        XmlEventAllocator,
        StreamReaderDelegate,
        EventReaderDelegate,
        XmlEventWriter,
        XmlStreamWriter,
        SchemaFactory,
        SchemaFactoryLoader,
        SchemaFactoryConfigurationError,
        TypeInfoProvider,
        ValidatorHandler,
        ValidatorHandlerImpl,
        TypeInfoProviderImpl,
        SchemaOptions,
        SchemaFactoryImpl,
        Schema,
        SchemaImpl,
        Validator,
        ValidatorImpl,
        SchemaEventSink,
        TransformSink,
        TemplatesSink,
        TransformFilter,
        SchemaEntityResolver,
        TransformFactory,
        TransformFactoryImpl,
        Transformer,
        TransformerImpl,
        Templates,
        TemplatesImpl,
        TransformError,
        TransformConfigurationError,
        TransformFactoryError,
        TransformSource,
        TransformResult,
        DomSource,
        DomResult,
        StreamSource,
        StreamResult,
        OutputKeys,
        InputSource,
        UriResolver,
        TransformErrorListener,
        Json,
        JsonBackend,
        Reader,
        ReaderImpl,
        ReaderFactory,
        ReaderFactoryImpl,
        CharacterReader,
        FilterReader,
        PushbackReader,
        NullReader,
        SequenceReader,
        StringReader,
        CharArrayReader,
        InputStreamReader,
        FileReader,
        BufferedReader,
        LineNumberInputStream,
        LineNumberReader,
        PipedReader,
        StringBufferInputStream,
        PipedInputStream,
        PipedOutputStream,
        StreamTokenizer,
        BufferedReaderLines,
        Writer,
        WriterImpl,
        WriterFactory,
        WriterFactoryImpl,
        JsonWriterOutput,
        JsonConfig,
        JsonProvider,
        JsonProviderImpl,
        JsonBuilderFactory,
        BuilderFactoryImpl,
        JsonKeyStrategy,
        JsonNode,
        RetainedCell,
        ObjectBuilder,
        ObjectBuilderImpl,
        ArrayBuilder,
        ArrayBuilderImpl,
        Value,
        Structure,
        Object,
        Array,
        String,
        Number,
        ValueType,
        Pointer,
        PointerImpl,
        MergePatch,
        MergePatchImpl,
        Patch,
        PatchImpl,
        PatchBuilder,
        PatchBuilderImpl,
        PatchOperation,
        Generator,
        GeneratorImpl,
        GeneratorFactory,
        GeneratorFactoryImpl,
        JsonGenerationError,
        JsonParser,
        JsonParserImpl,
        JsonModelParser,
        ParserFactory,
        ParserFactoryImpl,
        JsonParserView,
        JsonParserEvent,
        JsonLocation,
        JsonLocationImpl,
        ObjectImpl,
        ArrayImpl,
        StringImpl,
        NumberImpl,
        Literal,
        JsonError,
        JsonParsingError,
        Factory,
        Builder,
        Document,
        Element,
        Node,
        NodeList,
        Attr,
        NamedNodeMap,
        DocumentImpl,
        ElementImpl,
        NodeImpl,
        NodeListImpl,
        AttrImpl,
        AttributeMapImpl,
        DocumentFragment,
        CharacterData,
        Text,
        CData,
        Comment,
        ProcessingInstruction,
        FragmentImpl,
        CharacterDataImpl,
        TextImpl,
        CDataImpl,
        CommentImpl,
        ProcessingInstructionImpl,
        ElementTraversal,
        DomException,
        DOMImplementation,
        DocumentType,
        Entity,
        Notation,
        EntityReference,
        EntityImpl,
        NotationImpl,
        EntityReferenceImpl,
        DocumentTypeImpl,
        EntityMapImpl,
        NotationMapImpl,
        DOMImplementationLS,
        LSInput,
        LSOutput,
        LSException,
        DocumentView,
        AbstractView,
        DocumentTraversal,
        NodeIterator,
        TreeWalker,
        NodeFilter,
        DocumentRange,
        Range,
        RangeException,
        DomProvider,
        DOMImplementationRegistry,
        DOMConfiguration,
        DOMError,
        DOMErrorHandler,
        DOMLocator,
        DOMStringList,
        NameList,
        TypeInfo,
        UserDataHandler,
        DomConfigImpl,
        DomTypeImpl,
        DomUserData,
        DOMImplementationList,
        DOMImplementationSource,
        DocumentEvent,
        Event,
        EventListener,
        EventTarget,
        EventException,
        MutationEvent,
        UIEvent,
        MouseEvent,
        LSParser,
        LSLoadEvent,
        LSProgressEvent,
        LSResourceResolver,
        LSSerializer,
        LSParserFilter,
        LSSerializerFilter,
        EventImpl,
        MutationImpl,
        ListenerEntry,
        ProviderList,
        ParserLSImpl,
        SerializerLSImpl,
        InputImpl,
        OutputImpl,
        IteratorImpl,
        WalkerImpl,
        RangeImpl,
        SaxError,
        SaxParsingError,
        SaxNotRecognized,
        SaxNotSupported,
        SaxFactory,
        SaxFactoryImpl,
        SaxParser,
        SaxParserImpl,
        SaxAttributeList,
        SaxDocumentHandler,
        SaxHandlerBase,
        SaxLegacyParser,
        SaxParserFactory,
        SaxParserAdapter,
        SaxXmlReaderAdapter,
        SaxLegacyAttributes,
        SaxReader,
        SaxReaderImpl,
        SaxContentHandler,
        SaxErrorHandler,
        SaxDtdHandler,
        SaxEntityResolver,
        SaxDefaultHandler,
        SaxLexicalHandler,
        SaxDeclHandler,
        SaxEntityResolver2,
        SaxDefaultHandler2,
        SaxAttributes2,
        SaxAttributes2Impl,
        SaxLocator2,
        SaxLocator2Impl,
        SaxAttributes,
        SaxAttributesImpl,
        SaxLocator,
        SaxLocatorImpl,
        SaxHelperAttributes,
        SaxHelperAttributeList,
        SaxHelperLocator,
        SaxNamespaceSupport,
        SaxContext,
        XmlEventReader,
        XmlEventReaderImpl,
        XmlEvent,
        XmlEventImpl,
        XmlStartDocument,
        XmlStartDocumentImpl,
        XmlEndDocument,
        XmlEndDocumentImpl,
        XmlStartElement,
        XmlStartElementImpl,
        XmlEndElement,
        XmlEndElementImpl,
        XmlCharacters,
        XmlCharactersImpl,
        XmlComment,
        XmlCommentImpl,
        XmlProcessingInstruction,
        XmlProcessingInstructionImpl,
        XmlAttribute,
        XmlAttributeImpl,
        XmlNamespace,
        XmlNamespaceImpl,
        XmlEntityReference,
        XmlEntityDeclaration,
        XmlNotationDeclaration,
        XmlDTD,
        XmlStreamFilter,
        XmlEventFilter,
        XmlReporter,
        XmlResolver,
        XmlFactoryError,
        FilteredCursor,
        FilteredEvents,
        XmlEventFactory,
        XmlEventFactoryImpl,
        XmlEntityReferenceImpl,
        XmlDTDImpl,
        XmlOutputFactory,
        XmlOutputFactoryImpl,
        XmlStreamWriterImpl,
        XmlEventWriterImpl,
        XmlInputFactory,
        XmlInputFactoryImpl,
        XmlStreamConstants,
        XmlStreamReader,
        XmlStreamReaderImpl,
        XmlStreamError,
        XmlInternalStreamError,
        XmlLocation,
        XmlLocationImpl,
        ParserConfigError,
        ParserFactoryError,
        XmlConstants,
        XmlQualifiedName,
        XmlNamespaceContext,
        XmlNamespaceContextImpl,
    ];

    pub fn name(self) -> &'static str {
        match self {
            ByteArrayOutput => "java/io/ByteArrayOutputStream",
            Externalizable => "java/io/Externalizable",
            ObjectInput => "java/io/ObjectInput",
            ObjectOutput => "java/io/ObjectOutput",
            DataInput => "java/io/DataInput",
            DataOutput => "java/io/DataOutput",
            StringWriter => "java/io/StringWriter",
            Charset => "java/nio/charset/Charset",
            CharsetProvider => "java/nio/charset/spi/CharsetProvider",
            StandardCharsets => "java/nio/charset/StandardCharsets",
            UnsupportedEncoding => "java/io/UnsupportedEncodingException",
            MalformedByteSequence => {
                "com/sun/org/apache/xerces/internal/impl/io/MalformedByteSequenceException"
            }
            SourceLocator => "javax/xml/transform/SourceLocator",
            DomLocator => "javax/xml/transform/dom/DOMLocator",
            SaxSource => "javax/xml/transform/sax/SAXSource",
            SaxResult => "javax/xml/transform/sax/SAXResult",
            SaxTransformFactory => "javax/xml/transform/sax/SAXTransformerFactory",
            TransformerHandler => "javax/xml/transform/sax/TransformerHandler",
            TemplatesHandler => "javax/xml/transform/sax/TemplatesHandler",
            StaxSource => "javax/xml/transform/stax/StAXSource",
            StaxResult => "javax/xml/transform/stax/StAXResult",
            SaxFilter => "org/xml/sax/XMLFilter",
            SaxFilterImpl => "org/xml/sax/helpers/XMLFilterImpl",
            SaxXmlReaderFactory => "org/xml/sax/helpers/XMLReaderFactory",
            XmlEventAllocator => "javax/xml/stream/util/XMLEventAllocator",
            StreamReaderDelegate => "javax/xml/stream/util/StreamReaderDelegate",
            EventReaderDelegate => "javax/xml/stream/util/EventReaderDelegate",
            XmlEventConsumer => "javax/xml/stream/util/XMLEventConsumer",
            XmlEventWriter => "javax/xml/stream/XMLEventWriter",
            XmlStreamWriter => "javax/xml/stream/XMLStreamWriter",
            SchemaFactory => "javax/xml/validation/SchemaFactory",
            SchemaFactoryConfigurationError => "javax/xml/validation/SchemaFactoryConfigurationError",
            SchemaFactoryLoader => "javax/xml/validation/SchemaFactoryLoader",
            TypeInfoProvider => "javax/xml/validation/TypeInfoProvider",
            ValidatorHandler => "javax/xml/validation/ValidatorHandler",
            ValidatorHandlerImpl => "unjw/internal/XsdValidatorHandler",
            TypeInfoProviderImpl => "unjw/internal/XsdTypeInfoProvider",
            SchemaOptions => "unjw/internal/XsdOptions",
            SchemaFactoryImpl => "unjw/internal/XsdSchemaFactory",
            Schema => "javax/xml/validation/Schema",
            SchemaImpl => "unjw/internal/XsdSchema",
            Validator => "javax/xml/validation/Validator",
            ValidatorImpl => "unjw/internal/XsdValidator",
            SchemaEventSink => "unjw/internal/SchemaEventSink",
            TransformSink => "unjw/internal/TransformSink",
            TemplatesSink => "unjw/internal/TemplatesSink",
            TransformFilter => "unjw/internal/TransformFilter",
            SchemaEntityResolver => "unjw/internal/SchemaEntityResolver",
            TransformFactory => "javax/xml/transform/TransformerFactory",
            TransformFactoryImpl => "unjw/internal/XmlTransformerFactory",
            Transformer => "javax/xml/transform/Transformer",
            TransformerImpl => "unjw/internal/XmlTransformer",
            Templates => "javax/xml/transform/Templates",
            TemplatesImpl => "unjw/internal/XmlTemplates",
            TransformError => "javax/xml/transform/TransformerException",
            TransformConfigurationError => "javax/xml/transform/TransformerConfigurationException",
            TransformFactoryError => "javax/xml/transform/TransformerFactoryConfigurationError",
            TransformSource => "javax/xml/transform/Source",
            TransformResult => "javax/xml/transform/Result",
            DomSource => "javax/xml/transform/dom/DOMSource",
            DomResult => "javax/xml/transform/dom/DOMResult",
            StreamSource => "javax/xml/transform/stream/StreamSource",
            StreamResult => "javax/xml/transform/stream/StreamResult",
            OutputKeys => "javax/xml/transform/OutputKeys",
            InputSource => "org/xml/sax/InputSource",
            UriResolver => "javax/xml/transform/URIResolver",
            TransformErrorListener => "javax/xml/transform/ErrorListener",
            Json => "jakarta/json/Json",
            JsonBackend => "jakarta/json/UnjwJsonBackend",
            Reader => "jakarta/json/JsonReader",
            ReaderImpl => "unjw/internal/JsonReader",
            ReaderFactory => "jakarta/json/JsonReaderFactory",
            ReaderFactoryImpl => "unjw/internal/JsonReaderFactory",
            CharacterReader => "java/io/Reader",
            FilterReader => "java/io/FilterReader",
            PushbackReader => "java/io/PushbackReader",
            NullReader => "java/io/Reader$1",
            SequenceReader => "java/io/Reader$2",
            StringReader => "java/io/StringReader",
            CharArrayReader => "java/io/CharArrayReader",
            InputStreamReader => "java/io/InputStreamReader",
            FileReader => "java/io/FileReader",
            BufferedReader => "java/io/BufferedReader",
            LineNumberInputStream => "java/io/LineNumberInputStream",
            LineNumberReader => "java/io/LineNumberReader",
            PipedReader => "java/io/PipedReader",
            StringBufferInputStream => "java/io/StringBufferInputStream",
            PipedInputStream => "java/io/PipedInputStream",
            PipedOutputStream => "java/io/PipedOutputStream",
            StreamTokenizer => "java/io/StreamTokenizer",
            BufferedReaderLines => "java/io/BufferedReader$1",
            Writer => "jakarta/json/JsonWriter",
            WriterImpl => "unjw/internal/JsonWriter",
            WriterFactory => "jakarta/json/JsonWriterFactory",
            WriterFactoryImpl => "unjw/internal/JsonWriterFactory",
            JsonWriterOutput => "unjw/internal/JsonWriterOutput",
            JsonConfig => "jakarta/json/JsonConfig",
            JsonProvider => "jakarta/json/spi/JsonProvider",
            JsonProviderImpl => "jakarta/json/spi/UnjwJsonProvider",
            JsonBuilderFactory => "jakarta/json/JsonBuilderFactory",
            BuilderFactoryImpl => "jakarta/json/UnjwJsonBuilderFactory",
            JsonKeyStrategy => "jakarta/json/JsonConfig$KeyStrategy",
            JsonNode => "unjw/internal/JsonValue",
            ObjectBuilder => "jakarta/json/JsonObjectBuilder",
            ObjectBuilderImpl => "unjw/internal/JsonObjectBuilder",
            ArrayBuilder => "jakarta/json/JsonArrayBuilder",
            ArrayBuilderImpl => "unjw/internal/JsonArrayBuilder",
            Value => "jakarta/json/JsonValue",
            Structure => "jakarta/json/JsonStructure",
            Object => "jakarta/json/JsonObject",
            Array => "jakarta/json/JsonArray",
            String => "jakarta/json/JsonString",
            Number => "jakarta/json/JsonNumber",
            ValueType => "jakarta/json/JsonValue$ValueType",
            Pointer => "jakarta/json/JsonPointer",
            PointerImpl => "unjw/internal/JsonPointer",
            MergePatch => "jakarta/json/JsonMergePatch",
            MergePatchImpl => "unjw/internal/JsonMergePatch",
            Patch => "jakarta/json/JsonPatch",
            PatchImpl => "unjw/internal/JsonPatch",
            PatchBuilder => "jakarta/json/JsonPatchBuilder",
            PatchBuilderImpl => "unjw/internal/JsonPatchBuilder",
            PatchOperation => "jakarta/json/JsonPatch$Operation",
            Generator => "jakarta/json/stream/JsonGenerator",
            GeneratorImpl => "unjw/internal/JsonGenerator",
            GeneratorFactory => "jakarta/json/stream/JsonGeneratorFactory",
            GeneratorFactoryImpl => "unjw/internal/JsonGeneratorFactory",
            JsonGenerationError => "jakarta/json/stream/JsonGenerationException",
            JsonParser => "jakarta/json/stream/JsonParser",
            JsonParserImpl => "unjw/internal/JsonParser",
            JsonModelParser => "unjw/internal/JsonModelParser",
            ParserFactory => "jakarta/json/stream/JsonParserFactory",
            ParserFactoryImpl => "unjw/internal/JsonParserFactory",
            JsonParserView => "unjw/internal/JsonParserSpliterator",
            JsonParserEvent => "jakarta/json/stream/JsonParser$Event",
            JsonLocation => "jakarta/json/stream/JsonLocation",
            JsonLocationImpl => "unjw/internal/JsonLocation",
            RetainedCell => "unjw/internal/JsonRetentionCell",
            ObjectImpl => "unjw/internal/JsonObject",
            ArrayImpl => "unjw/internal/JsonArray",
            StringImpl => "unjw/internal/JsonString",
            NumberImpl => "unjw/internal/JsonNumber",
            Literal => "unjw/internal/JsonLiteral",
            JsonError => "jakarta/json/JsonException",
            JsonParsingError => "jakarta/json/stream/JsonParsingException",
            Factory => "javax/xml/parsers/DocumentBuilderFactory",
            Builder => "javax/xml/parsers/DocumentBuilder",
            Document => "org/w3c/dom/Document",
            Element => "org/w3c/dom/Element",
            Node => "org/w3c/dom/Node",
            NodeList => "org/w3c/dom/NodeList",
            Attr => "org/w3c/dom/Attr",
            NamedNodeMap => "org/w3c/dom/NamedNodeMap",
            DocumentImpl => "unjw/internal/XmlDocument",
            ElementImpl => "unjw/internal/XmlElement",
            NodeImpl => "unjw/internal/XmlNode",
            NodeListImpl => "unjw/internal/XmlNodeList",
            AttrImpl => "unjw/internal/XmlAttribute",
            AttributeMapImpl => "unjw/internal/XmlAttributeMap",
            DocumentFragment => "org/w3c/dom/DocumentFragment",
            CharacterData => "org/w3c/dom/CharacterData",
            Text => "org/w3c/dom/Text",
            CData => "org/w3c/dom/CDATASection",
            Comment => "org/w3c/dom/Comment",
            ProcessingInstruction => "org/w3c/dom/ProcessingInstruction",
            FragmentImpl => "unjw/internal/XmlFragment",
            CharacterDataImpl => "unjw/internal/XmlCharacterData",
            TextImpl => "unjw/internal/XmlText",
            CDataImpl => "unjw/internal/XmlCData",
            CommentImpl => "unjw/internal/XmlComment",
            ProcessingInstructionImpl => "unjw/internal/XmlProcessingInstruction",
            ElementTraversal => "org/w3c/dom/ElementTraversal",
            DomException => "org/w3c/dom/DOMException",
            DOMImplementation => "org/w3c/dom/DOMImplementation",
            DocumentType => "org/w3c/dom/DocumentType",
            Entity => "org/w3c/dom/Entity",
            Notation => "org/w3c/dom/Notation",
            EntityReference => "org/w3c/dom/EntityReference",
            EntityImpl => "unjw/internal/XmlEntityImpl",
            NotationImpl => "unjw/internal/XmlNotationImpl",
            EntityReferenceImpl => "unjw/internal/XmlEntityReferenceImpl",
            DocumentTypeImpl => "unjw/internal/XmlDocumentTypeImpl",
            EntityMapImpl => "unjw/internal/XmlEntityMapImpl",
            NotationMapImpl => "unjw/internal/XmlNotationMapImpl",

            DOMImplementationLS => "org/w3c/dom/ls/DOMImplementationLS",
            LSInput => "org/w3c/dom/ls/LSInput",
            LSOutput => "org/w3c/dom/ls/LSOutput",
            LSException => "org/w3c/dom/ls/LSException",
            DocumentView => "org/w3c/dom/views/DocumentView",
            AbstractView => "org/w3c/dom/views/AbstractView",
            DocumentTraversal => "org/w3c/dom/traversal/DocumentTraversal",
            NodeIterator => "org/w3c/dom/traversal/NodeIterator",
            TreeWalker => "org/w3c/dom/traversal/TreeWalker",
            NodeFilter => "org/w3c/dom/traversal/NodeFilter",
            DocumentRange => "org/w3c/dom/ranges/DocumentRange",
            Range => "org/w3c/dom/ranges/Range",
            RangeException => "org/w3c/dom/ranges/RangeException",
            DomProvider => "unjw/internal/XmlDomProvider",
            DOMImplementationRegistry => "org/w3c/dom/bootstrap/DOMImplementationRegistry",
            DOMConfiguration => "org/w3c/dom/DOMConfiguration",
            DOMError => "org/w3c/dom/DOMError",
            DOMErrorHandler => "org/w3c/dom/DOMErrorHandler",
            DOMLocator => "org/w3c/dom/DOMLocator",
            DOMStringList => "org/w3c/dom/DOMStringList",
            NameList => "org/w3c/dom/NameList",
            TypeInfo => "org/w3c/dom/TypeInfo",
            UserDataHandler => "org/w3c/dom/UserDataHandler",
            DomConfigImpl => "unjw/internal/DomConfigImpl",
            DomTypeImpl => "unjw/internal/DomTypeImpl",
            DomUserData => "unjw/internal/DomUserData",
            DOMImplementationList => "org/w3c/dom/DOMImplementationList",
            DOMImplementationSource => "org/w3c/dom/DOMImplementationSource",
            DocumentEvent => "org/w3c/dom/events/DocumentEvent",
            Event => "org/w3c/dom/events/Event",
            EventListener => "org/w3c/dom/events/EventListener",
            EventTarget => "org/w3c/dom/events/EventTarget",
            EventException => "org/w3c/dom/events/EventException",
            MutationEvent => "org/w3c/dom/events/MutationEvent",
            UIEvent => "org/w3c/dom/events/UIEvent",
            MouseEvent => "org/w3c/dom/events/MouseEvent",
            LSParser => "org/w3c/dom/ls/LSParser",
            LSLoadEvent => "org/w3c/dom/ls/LSLoadEvent",
            LSProgressEvent => "org/w3c/dom/ls/LSProgressEvent",
            LSResourceResolver => "org/w3c/dom/ls/LSResourceResolver",

            LSSerializer => "org/w3c/dom/ls/LSSerializer",
            LSParserFilter => "org/w3c/dom/ls/LSParserFilter",
            LSSerializerFilter => "org/w3c/dom/ls/LSSerializerFilter",
            EventImpl => "unjw/internal/XmlEventImpl",
            MutationImpl => "unjw/internal/XmlMutationImpl",
            ListenerEntry => "unjw/internal/XmlListenerEntry",
            ProviderList => "unjw/internal/XmlProviderList",
            ParserLSImpl => "unjw/internal/XmlParserLSImpl",
            SerializerLSImpl => "unjw/internal/XmlSerializerLSImpl",

            InputImpl => "unjw/internal/XmlInputImpl",
            OutputImpl => "unjw/internal/XmlOutputImpl",
            IteratorImpl => "unjw/internal/XmlIteratorImpl",
            WalkerImpl => "unjw/internal/XmlWalkerImpl",
            RangeImpl => "unjw/internal/XmlRangeImpl",

            SaxError => "org/xml/sax/SAXException",
            SaxParsingError => "org/xml/sax/SAXParseException",
            SaxNotRecognized => "org/xml/sax/SAXNotRecognizedException",
            SaxNotSupported => "org/xml/sax/SAXNotSupportedException",
            SaxFactory => "javax/xml/parsers/SAXParserFactory",
            SaxFactoryImpl => "unjw/internal/FastSaxParserFactory",
            SaxParser => "javax/xml/parsers/SAXParser",
            SaxParserImpl => "unjw/internal/FastSaxParser",
            SaxAttributeList => "org/xml/sax/AttributeList",
            SaxDocumentHandler => "org/xml/sax/DocumentHandler",
            SaxHandlerBase => "org/xml/sax/HandlerBase",
            SaxLegacyParser => "org/xml/sax/Parser",
            SaxParserFactory => "org/xml/sax/helpers/ParserFactory",
            SaxParserAdapter => "org/xml/sax/helpers/ParserAdapter",
            SaxXmlReaderAdapter => "org/xml/sax/helpers/XMLReaderAdapter",
            SaxLegacyAttributes => "unjw/internal/LegacySaxAttributes",
            SaxReader => "org/xml/sax/XMLReader",
            SaxReaderImpl => "unjw/internal/FastSaxReader",
            SaxContentHandler => "org/xml/sax/ContentHandler",
            SaxErrorHandler => "org/xml/sax/ErrorHandler",
            SaxDtdHandler => "org/xml/sax/DTDHandler",
            SaxEntityResolver => "org/xml/sax/EntityResolver",
            SaxDefaultHandler => "org/xml/sax/helpers/DefaultHandler",
            SaxLexicalHandler => "org/xml/sax/ext/LexicalHandler",
            SaxDeclHandler => "org/xml/sax/ext/DeclHandler",
            SaxEntityResolver2 => "org/xml/sax/ext/EntityResolver2",
            SaxDefaultHandler2 => "org/xml/sax/ext/DefaultHandler2",
            SaxAttributes2 => "org/xml/sax/ext/Attributes2",
            SaxAttributes2Impl => "org/xml/sax/ext/Attributes2Impl",
            SaxLocator2 => "org/xml/sax/ext/Locator2",
            SaxLocator2Impl => "org/xml/sax/ext/Locator2Impl",
            SaxAttributes => "org/xml/sax/Attributes",
            SaxAttributesImpl => "unjw/internal/FastSaxAttributes",
            SaxLocator => "org/xml/sax/Locator",
            SaxLocatorImpl => "unjw/internal/FastSaxLocator",
            SaxHelperAttributes => "org/xml/sax/helpers/AttributesImpl",
            SaxHelperAttributeList => "org/xml/sax/helpers/AttributeListImpl",
            SaxHelperLocator => "org/xml/sax/helpers/LocatorImpl",
            SaxNamespaceSupport => "org/xml/sax/helpers/NamespaceSupport",

            SaxContext => "unjw/internal/FastSaxContext",
            XmlEventReader => "javax/xml/stream/XMLEventReader",
            XmlEventReaderImpl => "unjw/internal/FastXmlEventReader",
            XmlEvent => "javax/xml/stream/events/XMLEvent",
            XmlEventImpl => "unjw/internal/FastXmlEvent",
            XmlStartDocument => "javax/xml/stream/events/StartDocument",
            XmlStartDocumentImpl => "unjw/internal/FastXmlStartDocument",
            XmlEndDocument => "javax/xml/stream/events/EndDocument",
            XmlEndDocumentImpl => "unjw/internal/FastXmlEndDocument",
            XmlStartElement => "javax/xml/stream/events/StartElement",
            XmlStartElementImpl => "unjw/internal/FastXmlStartElement",
            XmlEndElement => "javax/xml/stream/events/EndElement",
            XmlEndElementImpl => "unjw/internal/FastXmlEndElement",
            XmlCharacters => "javax/xml/stream/events/Characters",
            XmlCharactersImpl => "unjw/internal/FastXmlCharacters",
            XmlComment => "javax/xml/stream/events/Comment",
            XmlCommentImpl => "unjw/internal/FastXmlComment",
            XmlProcessingInstruction => "javax/xml/stream/events/ProcessingInstruction",
            XmlProcessingInstructionImpl => "unjw/internal/FastXmlProcessingInstruction",
            XmlAttribute => "javax/xml/stream/events/Attribute",
            XmlAttributeImpl => "unjw/internal/FastXmlAttribute",
            XmlNamespace => "javax/xml/stream/events/Namespace",
            XmlNamespaceImpl => "unjw/internal/FastXmlNamespace",
            XmlEntityReference => "javax/xml/stream/events/EntityReference",
            XmlEntityDeclaration => "javax/xml/stream/events/EntityDeclaration",
            XmlNotationDeclaration => "javax/xml/stream/events/NotationDeclaration",
            XmlDTD => "javax/xml/stream/events/DTD",
            XmlStreamFilter => "javax/xml/stream/StreamFilter",
            XmlEventFilter => "javax/xml/stream/EventFilter",
            XmlReporter => "javax/xml/stream/XMLReporter",
            XmlResolver => "javax/xml/stream/XMLResolver",
            XmlFactoryError => "javax/xml/stream/FactoryConfigurationError",
            FilteredCursor => "unjw/internal/FilteredCursor",
            FilteredEvents => "unjw/internal/FilteredEvents",
            XmlEventFactory => "javax/xml/stream/XMLEventFactory",
            XmlEventFactoryImpl => "unjw/internal/XmlEventFactory",
            XmlDTDImpl => "unjw/internal/XmlDTD",
            XmlEntityReferenceImpl => "unjw/internal/XmlReference",
            XmlOutputFactory => "javax/xml/stream/XMLOutputFactory",
            XmlOutputFactoryImpl => "unjw/internal/XmlOutputFactory",
            XmlStreamWriterImpl => "unjw/internal/XmlStreamWriter",
            XmlEventWriterImpl => "unjw/internal/XmlEventWriter",
            XmlInputFactory => "javax/xml/stream/XMLInputFactory",
            XmlInputFactoryImpl => "unjw/internal/FastXmlInputFactory",
            XmlStreamConstants => "javax/xml/stream/XMLStreamConstants",
            XmlStreamReader => "javax/xml/stream/XMLStreamReader",
            XmlStreamReaderImpl => "unjw/internal/FastXmlStreamReader",
            XmlStreamError => "javax/xml/stream/XMLStreamException",
            XmlInternalStreamError => "jdk/internal/util/xml/XMLStreamException",
            XmlLocation => "javax/xml/stream/Location",
            XmlLocationImpl => "unjw/internal/FastXmlLocation",
            ParserConfigError => "javax/xml/parsers/ParserConfigurationException",
            ParserFactoryError => "javax/xml/parsers/FactoryConfigurationError",
            XmlConstants => "javax/xml/XMLConstants",
            XmlQualifiedName => "javax/xml/namespace/QName",
            XmlNamespaceContext => "javax/xml/namespace/NamespaceContext",
            XmlNamespaceContextImpl => "unjw/internal/FastXmlNamespaceContext",
        }
    }

    pub fn access(self) -> u16 {
        match self {
            SaxAttributes2Impl | SaxLocator2Impl => PUBLIC,
            Reader
            | Externalizable
            | ObjectInput
            | ObjectOutput
            | DataInput
            | DataOutput
            | SourceLocator
            | DomLocator
            | TransformerHandler
            | TemplatesHandler
            | SaxFilter
            | XmlStreamFilter | XmlEventFilter | XmlResolver | XmlReporter
            | XmlEventConsumer | XmlEventAllocator
            | XmlEventWriter
            | XmlStreamWriter
            | TransformSource
            | TransformResult
            | Templates
            | UriResolver
            | TransformErrorListener
            | Writer
            | JsonBuilderFactory
            | ReaderFactory
            | WriterFactory
            | Value
            | Structure
            | Object
            | Array
            | String
            | Number
            | Document
            | Element
            | ElementTraversal
            | DOMImplementation
            | DocumentType | Entity | EntityReference | Notation
            | DOMImplementationLS
            | DOMConfiguration
            | DOMError
            | DOMErrorHandler
            | DOMLocator
            | DOMStringList
            | NameList
            | TypeInfo
            | UserDataHandler
            | DOMImplementationList
            | DOMImplementationSource
            | DocumentEvent
            | Event
            | EventListener
            | EventTarget
            | MutationEvent
            | UIEvent
            | MouseEvent
            | LSParser
            | LSLoadEvent
            | LSProgressEvent
            | LSResourceResolver
            | LSSerializer
            | LSParserFilter
            | LSSerializerFilter
            | LSInput
            | LSOutput
            | DocumentView
            | AbstractView
            | DocumentTraversal
            | NodeIterator
            | TreeWalker
            | NodeFilter
            | DocumentRange
            | Range
            | Node
            | NodeList
            | Attr
            | NamedNodeMap
            | ObjectBuilder
            | ArrayBuilder
            | Pointer
            | MergePatch
            | Patch
            | PatchBuilder
            | Generator
            | GeneratorFactory
            | JsonParser
            | ParserFactory
            | JsonLocation
            | DocumentFragment
            | CharacterData
            | Text
            | CData
            | Comment
            | SaxAttributeList | SaxDocumentHandler | SaxLegacyParser
            | SaxReader
            | SaxContentHandler
            | SaxErrorHandler
            | SaxDtdHandler
            | SaxEntityResolver
            | SaxLexicalHandler
            | SaxDeclHandler
            | SaxEntityResolver2
            | SaxAttributes2
            | SaxLocator2
            | SaxAttributes
            | SaxLocator
            | XmlEventReader
            | XmlEvent
            | XmlStartDocument
            | XmlEndDocument
            | XmlStartElement
            | XmlEndElement
            | XmlCharacters
            | XmlComment
            | XmlProcessingInstruction
            | XmlAttribute
            | XmlNamespace
            | XmlEntityReference
            | XmlEntityDeclaration
            | XmlNotationDeclaration
            | XmlDTD
            | XmlStreamConstants
            | XmlStreamReader
            | XmlLocation
            | XmlNamespaceContext
            | ProcessingInstruction => PUBLIC | ABSTRACT | INTERFACE,
            Json | JsonBackend | JsonConfig => PUBLIC | FINAL,
            ValueType | PatchOperation | JsonParserEvent | JsonKeyStrategy => PUBLIC | FINAL | ENUM,
            SaxSource | SaxResult | StaxSource | StaxResult => PUBLIC,
            SaxTransformFactory | SchemaFactory | Schema | Validator | SchemaFactoryLoader
            | TypeInfoProvider | ValidatorHandler => PUBLIC | ABSTRACT,
            CharacterReader | FilterReader | Transformer | TransformFactory | Charset
            | SaxFactory | SaxParser => PUBLIC | ABSTRACT,
            XmlOutputFactory | XmlEventFactory | XmlInputFactory | JsonProvider | CharsetProvider => PUBLIC | ABSTRACT,
            ByteArrayOutput
            | StringWriter
            | DomSource
            | DomResult
            | StreamSource
            | StreamResult
            | InputSource
            | UnsupportedEncoding
            | MalformedByteSequence
            | TransformError
            | TransformConfigurationError
            | TransformFactoryError | XmlFactoryError => PUBLIC,
            ParserConfigError | ParserFactoryError => PUBLIC,
            XmlConstants | SchemaFactoryConfigurationError => PUBLIC | FINAL,
            XmlStreamError | XmlInternalStreamError | XmlQualifiedName | StreamReaderDelegate | EventReaderDelegate => PUBLIC,
            StandardCharsets | OutputKeys => PUBLIC | FINAL,
            XmlEventImpl => ABSTRACT,
            DOMImplementationRegistry => PUBLIC | FINAL,
            JsonNode | NodeImpl | CharacterDataImpl => ABSTRACT,
            EventImpl | TextImpl | BufferedReaderLines | NullReader | SequenceReader => 0,
            StringReader
            | CharArrayReader
            | InputStreamReader
            | FileReader
            | BufferedReader
            | LineNumberInputStream
            | LineNumberReader
            | PipedReader
            | StringBufferInputStream
            | PipedInputStream
            | PipedOutputStream
            | PushbackReader
            | StreamTokenizer
            | SaxHelperAttributes | SaxHelperAttributeList | SaxHelperLocator | SaxNamespaceSupport
            | SaxHandlerBase | SaxParserFactory | SaxParserAdapter | SaxXmlReaderAdapter
            | SaxDefaultHandler
            | SaxFilterImpl
            | SaxDefaultHandler2 => PUBLIC,
            SchemaEventSink => 0,
            SaxXmlReaderFactory => PUBLIC | FINAL,
            JsonError | JsonParsingError | JsonGenerationError | Factory | Builder | SaxError
            | SaxParsingError | SaxNotRecognized | SaxNotSupported | DomException
            | EventException | LSException | RangeException => PUBLIC,
            _ => FINAL,
        }
    }

    pub fn parent(self) -> Builtin {
        match self {
            SaxAttributes2Impl => Builtin::Document(SaxHelperAttributes),
            SaxLocator2Impl => Builtin::Document(SaxHelperLocator),
            ValueType | PatchOperation | JsonParserEvent | JsonKeyStrategy => Builtin::Enum,
            JsonProviderImpl => Builtin::Document(JsonProvider),
            JsonError | DomException | EventException | LSException | RangeException => {
                Builtin::RuntimeException
            }
            DocumentImpl
            | ElementImpl
            | AttrImpl
            | FragmentImpl | EntityImpl | EntityReferenceImpl | NotationImpl | DocumentTypeImpl
            | CharacterDataImpl
            | ProcessingInstructionImpl => Builtin::Document(NodeImpl),
            MutationImpl => Builtin::Document(EventImpl),
            TextImpl | CommentImpl => Builtin::Document(CharacterDataImpl),
            CDataImpl => Builtin::Document(TextImpl),
            JsonParsingError | JsonGenerationError => Builtin::Document(JsonError),
            SaxError => Builtin::Exception,
            SaxParsingError | SaxNotRecognized | SaxNotSupported => Builtin::Document(SaxError),
            SaxFactoryImpl => Builtin::Document(SaxFactory),
            SaxParserImpl => Builtin::Document(SaxParser),
            SchemaEntityResolver => Builtin::Document(SaxDefaultHandler2),
            SaxDefaultHandler2 => Builtin::Document(SaxDefaultHandler),
            SchemaEventSink => Builtin::Document(SaxDefaultHandler2),
            TransformSink | TemplatesSink => Builtin::Document(SchemaEventSink),
            TransformFilter => Builtin::Document(SaxFilterImpl),
            XmlDTDImpl | XmlEntityReferenceImpl | XmlStartDocumentImpl
            | XmlEndDocumentImpl
            | XmlStartElementImpl
            | XmlEndElementImpl
            | XmlCharactersImpl
            | XmlCommentImpl
            | XmlProcessingInstructionImpl
            | XmlAttributeImpl
            | XmlNamespaceImpl => Builtin::Document(XmlEventImpl),
            FilteredEvents => Builtin::Document(EventReaderDelegate),
            XmlEventFactoryImpl => Builtin::Document(XmlEventFactory),
            XmlOutputFactoryImpl => Builtin::Document(XmlOutputFactory),
            XmlInputFactoryImpl => Builtin::Document(XmlInputFactory),
            XmlStreamError | XmlInternalStreamError => Builtin::Exception,
            NullReader | SequenceReader | StringReader | CharArrayReader | InputStreamReader
            | BufferedReader | PipedReader | FilterReader => Builtin::Document(CharacterReader),
            PushbackReader => Builtin::Document(FilterReader),
            FileReader => Builtin::Document(InputStreamReader),
            LineNumberInputStream => Builtin::FilterInputStream,
            LineNumberReader => Builtin::Document(BufferedReader),
            StringWriter => Builtin::Writer(super::writers::Class::Writer),
            ByteArrayOutput | PipedOutputStream => Builtin::OutputStream,
            StringBufferInputStream | PipedInputStream => Builtin::InputStream,
            JsonWriterOutput => Builtin::FilterOutputStream,
            UnsupportedEncoding => Builtin::IOException,
            MalformedByteSequence => Builtin::CharConversionException,
            TransformError => Builtin::Exception,
            TransformConfigurationError => Builtin::Document(TransformError),
            ParserFactoryError | TransformFactoryError | XmlFactoryError | SchemaFactoryConfigurationError => Builtin::Error,
            ParserConfigError => Builtin::Exception,
            SchemaFactoryImpl => Builtin::Document(SchemaFactory),
            SchemaImpl => Builtin::Document(Schema),
            ValidatorImpl => Builtin::Document(Validator),
            ValidatorHandlerImpl => Builtin::Document(ValidatorHandler),
            TypeInfoProviderImpl => Builtin::Document(TypeInfoProvider),
            TransformFactoryImpl => Builtin::Document(SaxTransformFactory),
            SaxTransformFactory => Builtin::Document(TransformFactory),
            TransformerImpl => Builtin::Document(Transformer),
            ObjectImpl | ArrayImpl | StringImpl | NumberImpl | Literal => {
                Builtin::Document(JsonNode)
            }
            _ => Builtin::Object,
        }
    }

    pub fn interfaces(self) -> &'static [Builtin] {
        use Builtin::Document as Api;
        match self {
            Reader | Writer => &[Builtin::Closeable],
            CharacterReader => &[
                Builtin::Nio(super::nio::Class::Readable),
                Builtin::Closeable,
            ],
            BufferedReaderLines => &[Builtin::Collections(super::collections::Class::Iterator)],
            Externalizable => &[Builtin::Serializable],
            ObjectInput => &[Api(DataInput), Builtin::AutoCloseable],
            ObjectOutput => &[Api(DataOutput), Builtin::AutoCloseable],
            ReaderImpl => &[Api(Reader)],
            ReaderFactoryImpl => &[Api(ReaderFactory)],
            DomLocator => &[Api(SourceLocator)],
            SaxFilter => &[Api(SaxReader)],
            SaxFilterImpl => &[Api(SaxFilter), Api(SaxEntityResolver), Api(SaxDtdHandler), Api(SaxContentHandler), Api(SaxErrorHandler)],
            ValidatorHandler => &[Api(SaxContentHandler)],
            XmlEventWriter => &[Api(XmlEventConsumer)],
            TransformSink => &[Api(TransformerHandler)],
            TemplatesSink => &[Api(TemplatesHandler)],
            TemplatesHandler => &[Api(SaxContentHandler)],
            TemplatesImpl => &[Api(Templates)],
            TransformerHandler => &[
                Api(SaxContentHandler),
                Api(SaxLexicalHandler),
                Api(SaxDtdHandler),
            ],
            SaxSource | StaxSource => &[Api(TransformSource)],
            SaxResult | StaxResult => &[Api(TransformResult)],
            DomSource | StreamSource => &[Api(TransformSource)],
            DomResult | StreamResult => &[Api(TransformResult)],
            WriterImpl => &[Api(Writer)],
            WriterFactoryImpl => &[Api(WriterFactory)],
            ObjectBuilderImpl => &[Api(ObjectBuilder)],
            ArrayBuilderImpl => &[Api(ArrayBuilder)],
            BuilderFactoryImpl => &[Api(JsonBuilderFactory)],
            PointerImpl => &[Api(Pointer)],
            MergePatchImpl => &[Api(MergePatch)],
            PatchImpl => &[Api(Patch)],
            PatchBuilderImpl => &[Api(PatchBuilder)],
            Generator => &[Builtin::Flushable, Builtin::Closeable],
            GeneratorImpl => &[Api(Generator)],
            GeneratorFactoryImpl => &[Api(GeneratorFactory)],
            ParserFactoryImpl => &[Api(ParserFactory)],
            JsonParser => &[Builtin::Closeable],
            JsonParserImpl | JsonModelParser => &[Api(JsonParser)],
            JsonParserView => &[Builtin::Collections(super::collections::Class::Spliterator)],
            JsonLocationImpl => &[Api(JsonLocation)],
            Structure | String | Number | Literal => &[Api(Value)],
            Object => &[Api(Structure), Builtin::Collections(super::collections::Class::Map)],
            Array => &[
                Api(Structure),
                Builtin::Collections(super::collections::Class::List),
            ],
            ObjectImpl => &[Api(Object)],
            ArrayImpl => &[Api(Array)],
            StringImpl => &[Api(String)],
            NumberImpl => &[Api(Number)],
            Document
            | DocumentType | Entity | EntityReference | Notation
            | Element
            | Attr
            | DocumentFragment
            | CharacterData
            | ProcessingInstruction => &[Api(Node)],
            Text | Comment => &[Api(CharacterData)],
            CData => &[Api(Text)],
            FragmentImpl => &[Api(DocumentFragment)],
            EntityImpl => &[Api(Entity)],
            EntityReferenceImpl => &[Api(EntityReference)],
            DocumentTypeImpl => &[Api(DocumentType)],
            NotationImpl => &[Api(Notation)],
            CharacterDataImpl => &[Api(CharacterData)],
            TextImpl => &[Api(Text)],
            CDataImpl => &[Api(CData)],
            CommentImpl => &[Api(Comment)],
            ProcessingInstructionImpl => &[Api(ProcessingInstruction)],
            DocumentImpl => &[
                Api(Document),
                Api(DocumentRange),
                Api(DocumentTraversal),
                Api(DocumentEvent),
            ],
            NodeImpl => &[Api(Node), Api(EventTarget)],
            LSLoadEvent | LSProgressEvent | UIEvent | MutationEvent => &[Api(Event)],
            MouseEvent => &[Api(UIEvent)],
            LSSerializerFilter => &[Api(NodeFilter)],
            EventImpl => &[Api(Event)],
            MutationImpl => &[Api(MutationEvent)],
            DomConfigImpl => &[Api(DOMConfiguration), Api(DOMStringList)],
            DomTypeImpl => &[Api(TypeInfo)],
            ProviderList => &[Api(DOMImplementationList)],
            ParserLSImpl => &[Api(LSParser)],
            SerializerLSImpl => &[Api(LSSerializer)],

            DomProvider => &[Api(DOMImplementation), Api(DOMImplementationLS)],
            InputImpl => &[Api(LSInput)],
            OutputImpl => &[Api(LSOutput)],
            IteratorImpl => &[Api(NodeIterator)],
            WalkerImpl => &[Api(TreeWalker)],
            RangeImpl => &[Api(Range)],

            ElementImpl => &[Api(Element), Api(ElementTraversal), Api(TypeInfo)],
            NodeListImpl => &[Api(NodeList)],
            AttrImpl => &[Api(Attr), Api(NodeList), Api(TypeInfo)],
            AttributeMapImpl | EntityMapImpl | NotationMapImpl => &[Api(NamedNodeMap)],
            SaxReaderImpl => &[Api(SaxReader), Api(SaxLegacyParser)],
            SaxHandlerBase => &[Api(SaxEntityResolver), Api(SaxDtdHandler), Api(SaxDocumentHandler), Api(SaxErrorHandler)],
            SaxLegacyAttributes => &[Api(SaxAttributeList)],
            SaxXmlReaderAdapter => &[Api(SaxLegacyParser), Api(SaxContentHandler)],
            SaxParserAdapter => &[Api(SaxReader), Api(SaxDocumentHandler)],
            SaxAttributes2 => &[Api(SaxAttributes)],
            SaxLocator2 => &[Api(SaxLocator)],
            SaxAttributes2Impl => &[Api(SaxAttributes2)],
            SaxAttributesImpl => &[Api(SaxAttributes2), Api(SaxAttributeList)],
            SaxLocator2Impl | SaxLocatorImpl => &[Api(SaxLocator2)],
            SaxHelperAttributes => &[Api(SaxAttributes)],
            SaxHelperAttributeList => &[Api(SaxAttributeList)],
            SaxHelperLocator => &[Api(SaxLocator)],
            SaxDefaultHandler => &[
                Api(SaxContentHandler),
                Api(SaxErrorHandler),
                Api(SaxDtdHandler),
                Api(SaxEntityResolver),
            ],
            SaxEntityResolver2 => &[Api(SaxEntityResolver)],
            SaxDefaultHandler2 => &[
                Api(SaxLexicalHandler),
                Api(SaxDeclHandler),
                Api(SaxEntityResolver2),
            ],
            XmlEventReader => &[Builtin::Collections(super::collections::Class::Iterator)],
            XmlEvent => &[Api(XmlStreamConstants)],
            XmlNamespace => &[Api(XmlAttribute)],
            XmlStartDocument => &[Api(XmlEvent)],
            XmlEndDocument => &[Api(XmlEvent)],
            XmlStartElement => &[Api(XmlEvent)],
            XmlEndElement => &[Api(XmlEvent)],
            XmlCharacters => &[Api(XmlEvent)],
            XmlComment => &[Api(XmlEvent)],
            XmlProcessingInstruction => &[Api(XmlEvent)],
            XmlAttribute => &[Api(XmlEvent)],
            XmlEntityReference => &[Api(XmlEvent)],
            XmlEntityDeclaration => &[Api(XmlEvent)],
            XmlNotationDeclaration => &[Api(XmlEvent)],
            XmlDTD => &[Api(XmlEvent)],
            XmlEventReaderImpl | EventReaderDelegate => &[Api(XmlEventReader)],
            XmlDTDImpl => &[Api(XmlDTD)],
            XmlEntityReferenceImpl => &[Api(XmlEntityReference)],
            XmlStreamWriterImpl => &[Api(XmlStreamWriter)],
            XmlEventWriterImpl => &[Api(XmlEventWriter)],
            XmlEventImpl => &[Api(XmlEvent)],
            XmlStartDocumentImpl => &[Api(XmlStartDocument)],
            XmlEndDocumentImpl => &[Api(XmlEndDocument)],
            XmlStartElementImpl => &[Api(XmlStartElement)],
            XmlEndElementImpl => &[Api(XmlEndElement)],
            XmlCharactersImpl => &[Api(XmlCharacters)],
            XmlCommentImpl => &[Api(XmlComment)],
            XmlProcessingInstructionImpl => &[Api(XmlProcessingInstruction)],
            XmlAttributeImpl => &[Api(XmlAttribute)],
            XmlNamespaceImpl => &[Api(XmlNamespace)],
            XmlStreamReader => &[Api(XmlStreamConstants)],
            XmlStreamReaderImpl | FilteredCursor | StreamReaderDelegate => &[Api(XmlStreamReader)],
            XmlLocationImpl => &[Api(XmlLocation)],
            XmlNamespaceContextImpl => &[Api(XmlNamespaceContext)],
            XmlQualifiedName => &[Builtin::Serializable],
            _ => &[],
        }
    }

    pub fn fields(self) -> &'static [ValType] {
        match self {
            Factory => &[ValType::I32, PAYLOAD, PAYLOAD],
            Builder => &[ValType::I32, PAYLOAD, PAYLOAD, PAYLOAD],
            ReaderImpl => &[PAYLOAD, ValType::I32],
            CharacterReader => &[PAYLOAD; READER_FIELDS as usize],
            FilterReader => &[PAYLOAD],
            PushbackReader => &[PAYLOAD, ValType::I32],
            NullReader => &[ValType::I32],
            SequenceReader => &[ValType::I32, PAYLOAD, ValType::I32, ValType::I32],
            StringReader | StringBufferInputStream => &[PAYLOAD, ValType::I32, ValType::I32],
            WriterImpl => &[PAYLOAD, ValType::I32, ValType::I32],
            ReaderFactoryImpl | WriterFactoryImpl | BuilderFactoryImpl => &[ValType::I32, PAYLOAD],
            CharArrayReader => array_reader::FIELDS,
            InputStreamReader => input_reader::FIELDS,
            BufferedReader => buffered_reader::FIELDS,
            LineNumberInputStream => &[ValType::I32; 4],
            LineNumberReader => line_number_reader::FIELDS,
            PipedReader | PipedInputStream => pipe::FIELDS,
            PipedOutputStream => &[PAYLOAD],
            StreamTokenizer => stream_tokenizer::FIELDS,
            BufferedReaderLines => &[PAYLOAD; 2],
            ByteArrayOutput => &[PAYLOAD, ValType::I32],
            StringWriter => &[PAYLOAD],
            Charset => &[PAYLOAD, PAYLOAD],
            SaxSource => &[PAYLOAD; 2],
            SaxResult | StaxSource | StaxResult => &[PAYLOAD; 3],
            TransformError => &[PAYLOAD],
            TemplatesImpl => &[EXTERN,PAYLOAD,PAYLOAD],
            Transformer => &[EXTERN, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, EXTERN],
            SchemaFactoryImpl => &[PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32, PAYLOAD, PAYLOAD, ValType::I32],
            SchemaEntityResolver => &[PAYLOAD],
            SchemaImpl => &[EXTERN, ValType::I32, PAYLOAD, ValType::I32, PAYLOAD, PAYLOAD],
            SchemaOptions => &[ValType::I32],
            ValidatorHandlerImpl => &[PAYLOAD, EXTERN, PAYLOAD, ValType::I32, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32, PAYLOAD, PAYLOAD, EXTERN],
            TypeInfoProviderImpl | DomTypeImpl => &[EXTERN, ValType::I32],
            SchemaEventSink => &[EXTERN, PAYLOAD, ValType::I32],
            TransformSink | TemplatesSink => &[PAYLOAD; 3],
            TransformFilter => &[PAYLOAD],
            ValidatorImpl => &[PAYLOAD, EXTERN, PAYLOAD, ValType::I32, ValType::I32, PAYLOAD, PAYLOAD, PAYLOAD],
            TransformFactory => &[PAYLOAD, PAYLOAD, ValType::I32, PAYLOAD, PAYLOAD, PAYLOAD],
            DomSource => &[PAYLOAD; 2],
            DomResult | StreamResult => &[PAYLOAD; 3],
            StreamSource | InputSource => &[PAYLOAD; 5],
            JsonNode => &[EXTERN],
            ObjectImpl | ArrayImpl => &[PAYLOAD],
            ObjectBuilderImpl | ArrayBuilderImpl => &[EXTERN, PAYLOAD],
            NumberImpl => &[PAYLOAD, PAYLOAD, ValType::I32],
            RetainedCell => &[EXTERN, PAYLOAD, EXTERN],
            PointerImpl => &[EXTERN, PAYLOAD],
            MergePatchImpl | PatchImpl | PatchBuilderImpl => &[PAYLOAD],
            GeneratorImpl => &[EXTERN, PAYLOAD],
            GeneratorFactoryImpl => &[ValType::I32, PAYLOAD],
            ParserFactoryImpl => &[PAYLOAD],
            JsonParserImpl | JsonModelParser => {
                &[EXTERN, PAYLOAD, PAYLOAD, ValType::I32, ValType::I32]
            }
            JsonParserView => json_parser::stream::FIELDS,
            JsonLocationImpl => &[ValType::I64; 3],
            JsonParsingError => &[PAYLOAD],
            NodeListImpl | AttributeMapImpl | EntityMapImpl | NotationMapImpl => &[EXTERN, PAYLOAD],
            // Field 2 is the document cache or element attribute map. Keep its ABI stable.
            NodeImpl => &[EXTERN, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD],
            DocumentTypeImpl => &[PAYLOAD, PAYLOAD],
            // Configuration, ranges, event flags, attribute listeners, listener
            // scope, previous root or doctype, and owners of shared clone children.
            DocumentImpl => &[PAYLOAD, PAYLOAD, ValType::I32, ValType::I32, PAYLOAD, PAYLOAD, PAYLOAD],
            DomConfigImpl => &[PAYLOAD; dom::level3::PARAMETERS.len()],
            DomUserData => &[PAYLOAD; 5],
            DomException | EventException | LSException | RangeException => &[ValType::I32],
            DOMImplementationRegistry => &[PAYLOAD],
            ProviderList => &[PAYLOAD],
            DomProvider => &[ValType::I32],
            EventImpl => &[
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                ValType::I32,
                ValType::I32,
                ValType::I32,
                ValType::I64,
                ValType::I32,
                ValType::I32,
                ValType::I32,
            ],
            MutationImpl => &[PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32],
            ListenerEntry => &[PAYLOAD, PAYLOAD, ValType::I32, PAYLOAD, PAYLOAD],
            SerializerLSImpl => &[PAYLOAD, PAYLOAD, PAYLOAD],
            ParserLSImpl => &[PAYLOAD, ValType::I32, PAYLOAD],
            InputImpl => &[
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                ValType::I32,
            ],
            OutputImpl => &[PAYLOAD; 4],
            IteratorImpl => &[PAYLOAD, ValType::I32, PAYLOAD, ValType::I32,
                PAYLOAD, ValType::I32, ValType::I32, EXTERN],
            WalkerImpl => &[
                PAYLOAD,
                ValType::I32,
                PAYLOAD,
                ValType::I32,
                PAYLOAD,
                ValType::I32,
                ValType::I32,
            ],
            RangeImpl => &[
                PAYLOAD,
                PAYLOAD,
                ValType::I32,
                PAYLOAD,
                ValType::I32,
                ValType::I32,
                PAYLOAD, // next live range
                PAYLOAD, // previous live range
            ],
            SaxFactory => &[ValType::I32, PAYLOAD],
            SaxError => &[PAYLOAD],
            SaxParserImpl => &[PAYLOAD; 2],
            SaxAttributesImpl | SaxAttributes2Impl => &[PAYLOAD],
            SaxLocator2Impl => &[PAYLOAD, PAYLOAD],
            SaxLocatorImpl => &[PAYLOAD, PAYLOAD, ValType::I32, ValType::I32, PAYLOAD, PAYLOAD],
            SaxFilterImpl => &[PAYLOAD; 5],
            SaxReaderImpl => &[
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                ValType::I32,
                ValType::I32,
                PAYLOAD,
                ValType::I32,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
            ],
            SaxLegacyAttributes => &[PAYLOAD],
            SaxXmlReaderAdapter => &[PAYLOAD, PAYLOAD],
            SaxParserAdapter => &[
                PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32,
                ValType::I32, PAYLOAD, PAYLOAD, PAYLOAD,
            ],
            SaxHelperAttributes | SaxHelperAttributeList => &[PAYLOAD, ValType::I32],
            SaxNamespaceSupport => &[EXTERN],
            SaxHelperLocator | SaxParsingError => &[PAYLOAD, PAYLOAD, ValType::I32, ValType::I32],
            SaxContext => &[PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32, PAYLOAD],
            StreamReaderDelegate | EventReaderDelegate => &[PAYLOAD],
            XmlEventReaderImpl => &[PAYLOAD, PAYLOAD, ValType::I32, ValType::I32, ValType::I32, PAYLOAD],
            XmlEventImpl => &[
                ValType::I32,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                ValType::I32,
            ],
            XmlOutputFactoryImpl => &[ValType::I32],
            XmlStreamWriterImpl => &[EXTERN, PAYLOAD, PAYLOAD, ValType::I32],
            XmlEventWriterImpl | XmlEventFactoryImpl | FilteredEvents => &[PAYLOAD],
            FilteredCursor => &[PAYLOAD; 2],
            XmlInputFactory => &[ValType::I32, PAYLOAD, PAYLOAD, PAYLOAD],
            XmlStreamReaderImpl => &[EXTERN, PAYLOAD, PAYLOAD, ValType::I32, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD],
            XmlLocationImpl => &[PAYLOAD, ValType::I32, ValType::I32, ValType::I32],
            XmlStreamError => &[PAYLOAD; 2],
            XmlQualifiedName => &[PAYLOAD; 3],
            XmlNamespaceContextImpl => &[EXTERN],
            _ => &[],
        }
    }
}

#[derive(Clone, Copy)]
enum Op {
    CharsetProviderInit,
    Abstract,
    ReaderInit(bool),
    ReaderReadOne,
    ReaderReadArray,
    ReaderReady,
    StringReaderInit,
    StreamIo(streams::Op),
    StringWriter(string_writer::Method),
    Validation(validation::Op),
    Transform(transform::Op),
    Sax(sax::Method),
    Stax(stax::Method),
    StringReaderRead,
    StringReaderReady,
    StringReaderClose,
    ArrayReader(array_reader::Op),
    InputReader(input_reader::Method),
    FileReader(file_reader::Method),
    BufferedReader(buffered_reader::Method),
    LineNumberReader(line_number_reader::Method),
    Filter(filter_reader::Method),
    StringBufferInput(string_buffer_input::Method),
    LineNumberInput(line_number_input::Method),
    Pipe(pipe::Method),
    StreamTokenizer(stream_tokenizer::Method),
    ReaderDefault(reader_defaults::Method),
    ReaderValue(reader_values::Method),
    SequenceReader(reader_values::sequence::Method),
    BuildJson(builders::Op),
    JsonPointer(json_pointer::Method),
    JsonMergePatch(json_merge_patch::Method),
    JsonPatch(json_patch::Method),
    JsonGenerator(json_generator::Method),
    JsonFactory(json_factory::Method),
    JsonDocument(json_document::Method),
    JsonProvider(json_provider::Method),
    JsonBuilderFactory(json_builder_factory::Method),
    JsonParser(json_parser::Method),
    Kind,
    As(i32),
    Size,
    Empty,
    Integral,
    IntValue,
    ConvertNumber(i32),
    JsonMap(&'static str),
    JsonMapComparison(super::collections::map::Method),
    JsonListMethod(&'static str, &'static str),
    JsonValues(bool),
    JsonStringCompare(bool),
    JsonAtPointer,
    BigJsonNumber(json_numbers::Value),
    JsonNumberMethod(json_numbers::Method),
    Sub(i32, i32),
    Scalar(i32, i32, bool),
    Text(i32, bool),
    Dom(dom::Op),
    NewFactory(bool, bool, u16),
    ParserInit,
    ParseLocation(bool),
    ExpandEntities(bool),
    ParserFeature(bool),
    ParserAttribute(bool),
    ParserSet(i32),
    ParserGet(i32),
    NewBuilder,
    BuilderResolver(bool),
    BuilderSchema(bool),
    BuilderErrors,
    Parse,
    Values,
    ValueOf,
}

#[derive(Clone, Copy)]
pub(super) struct Method {
    op: Op,
    pub flags: u16,
}

impl Method {
    runtime_methods! {
        class, name, descriptor => Op;
        (CharsetProvider, "<init>", "()V") => Op::CharsetProviderInit,
        (CharsetProvider, "charsets", "()Ljava/util/Iterator;") => Op::Abstract,
        (CharsetProvider, "charsetForName", "(Ljava/lang/String;)Ljava/nio/charset/Charset;") => Op::Abstract,
        (CharacterReader, "<init>", "()V") => Op::ReaderInit(false),
        (CharacterReader, "<init>", "(Ljava/lang/Object;)V") => Op::ReaderInit(true),
        (CharacterReader, "read", "()I") => Op::ReaderReadOne,
        (CharacterReader, "read", "([C)I") => Op::ReaderReadArray,
        (CharacterReader, "read", "([CII)I") => Op::Abstract,
        (CharacterReader, "ready", "()Z") => Op::ReaderReady,
        (CharacterReader, "close", "()V") => Op::Abstract,
        (StringReader, "<init>", "(Ljava/lang/String;)V") => Op::StringReaderInit,
        (StringReader | CharArrayReader, "read", "()I") => Op::ArrayReader(array_reader::Op::ReadOne(class == StringReader)),
        (CharArrayReader, "read", "(Ljava/nio/CharBuffer;)I") => Op::ArrayReader(array_reader::Op::ReadBuffer),
        (StringReader, "read", "([CII)I") => Op::StringReaderRead,
        (StringReader, "ready", "()Z") => Op::StringReaderReady,
        (StringReader, "close", "()V") => Op::StringReaderClose,
        (CharArrayReader, "<init>", "([C)V" | "([CII)V") => Op::ArrayReader(array_reader::Op::Init(descriptor == "([CII)V")),
        (CharArrayReader, "read", "([CII)I") => Op::ArrayReader(array_reader::Op::Read),
        (CharArrayReader, "skip", "(J)J") => Op::ArrayReader(array_reader::Op::Skip),
        (CharArrayReader, "ready", "()Z") => Op::ArrayReader(array_reader::Op::Ready),
        (CharArrayReader, "markSupported", "()Z") => Op::ArrayReader(array_reader::Op::MarkSupported),
        (CharArrayReader, "mark", "(I)V") => Op::ArrayReader(array_reader::Op::Mark),
        (CharArrayReader, "reset", "()V") => Op::ArrayReader(array_reader::Op::Reset),
        (CharArrayReader, "close", "()V") => Op::StringReaderClose,
        (Value | ObjectImpl | ArrayImpl | StringImpl | NumberImpl | Literal, "getValueType", TYPE) => Op::Kind,
        (Value | ObjectImpl | ArrayImpl | StringImpl | NumberImpl | Literal, "asJsonObject", GET_OBJECT) => Op::As(doc::OBJECT),
        (Value | ObjectImpl | ArrayImpl | StringImpl | NumberImpl | Literal, "asJsonArray", GET_ARRAY) => Op::As(doc::ARRAY),
        (Object | ObjectImpl | Array | ArrayImpl, "size", "()I") => Op::Size,
        (Object | ObjectImpl | Array | ArrayImpl, "isEmpty", "()Z") => Op::Empty,
        (ObjectImpl, "entrySet", "()Ljava/util/Set;") => Op::JsonMap("entrySet"),
        (ObjectImpl, "equals", "(Ljava/lang/Object;)Z") => Op::JsonMapComparison(super::collections::map::Method::Equals),
        (ObjectImpl, "hashCode", "()I") => Op::JsonMapComparison(super::collections::map::Method::HashCode),
        (ArrayImpl, "equals", "(Ljava/lang/Object;)Z") => Op::JsonListMethod("equals", "(Ljava/lang/Object;)Z"),
        (ArrayImpl, "hashCode", "()I") => Op::JsonListMethod("hashCode", "()I"),
        (ArrayImpl, "iterator", "()Ljava/util/Iterator;") => Op::JsonListMethod("iterator", "()Ljava/util/Iterator;"),
        (ArrayImpl, "listIterator", "()Ljava/util/ListIterator;") => Op::JsonListMethod("listIterator", "()Ljava/util/ListIterator;"),
        (ArrayImpl, "listIterator", "(I)Ljava/util/ListIterator;") => Op::JsonListMethod("listIterator", "(I)Ljava/util/ListIterator;"),
        (ObjectImpl, "keySet", "()Ljava/util/Set;") => Op::JsonMap("keySet"),
        (ObjectImpl, "values", "()Ljava/util/Collection;") => Op::JsonMap("values"),
        (Object | ObjectImpl, "containsKey", "(Ljava/lang/Object;)Z") => Op::Scalar(doc::MEMBER, 0, false),
        (Object | ObjectImpl, "get", "(Ljava/lang/Object;)Ljava/lang/Object;") => Op::Sub(doc::MEMBER, 0),
        (Object | ObjectImpl, "getJsonObject", "(Ljava/lang/String;)Ljakarta/json/JsonObject;") => Op::Sub(doc::MEMBER, doc::OBJECT),
        (Object | ObjectImpl, "getJsonArray", "(Ljava/lang/String;)Ljakarta/json/JsonArray;") => Op::Sub(doc::MEMBER, doc::ARRAY),
        (Object | ObjectImpl, "getJsonString", "(Ljava/lang/String;)Ljakarta/json/JsonString;") => Op::Sub(doc::MEMBER, doc::STRING),
        (Object | ObjectImpl, "getJsonNumber", "(Ljava/lang/String;)Ljakarta/json/JsonNumber;") => Op::Sub(doc::MEMBER, doc::NUMBER),
        (Object | ObjectImpl, "getString", "(Ljava/lang/String;)Ljava/lang/String;") => Op::Scalar(doc::MEMBER, doc::STRING, false),
        (Object | ObjectImpl, "getInt", "(Ljava/lang/String;)I") => Op::Scalar(doc::MEMBER, doc::NUMBER, false),
        (Object | ObjectImpl, "getBoolean", "(Ljava/lang/String;)Z") => Op::Scalar(doc::MEMBER, doc::TRUE, false),
        (Object | ObjectImpl, "getString", "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;") => Op::Scalar(doc::MEMBER, doc::STRING, true),
        (Object | ObjectImpl, "getInt", "(Ljava/lang/String;I)I") => Op::Scalar(doc::MEMBER, doc::NUMBER, true),
        (Object | ObjectImpl, "getBoolean", "(Ljava/lang/String;Z)Z") => Op::Scalar(doc::MEMBER, doc::TRUE, true),
        (Object | ObjectImpl, "isNull", "(Ljava/lang/String;)Z") => Op::Scalar(doc::MEMBER, doc::NULL, false),
        (Array | ArrayImpl, "get", "(I)Ljava/lang/Object;" | "(I)Ljakarta/json/JsonValue;") => Op::Sub(doc::ITEM, 0),
        (Array | ArrayImpl, "getJsonObject", "(I)Ljakarta/json/JsonObject;") => Op::Sub(doc::ITEM, doc::OBJECT),
        (Array | ArrayImpl, "getJsonArray", "(I)Ljakarta/json/JsonArray;") => Op::Sub(doc::ITEM, doc::ARRAY),
        (Array | ArrayImpl, "getJsonString", "(I)Ljakarta/json/JsonString;") => Op::Sub(doc::ITEM, doc::STRING),
        (Array | ArrayImpl, "getJsonNumber", "(I)Ljakarta/json/JsonNumber;") => Op::Sub(doc::ITEM, doc::NUMBER),
        (Array | ArrayImpl, "getString", "(I)Ljava/lang/String;") => Op::Scalar(doc::ITEM, doc::STRING, false),
        (Array | ArrayImpl, "getInt", "(I)I") => Op::Scalar(doc::ITEM, doc::NUMBER, false),
        (Array | ArrayImpl, "getBoolean", "(I)Z") => Op::Scalar(doc::ITEM, doc::TRUE, false),
        (Array | ArrayImpl, "getString", "(ILjava/lang/String;)Ljava/lang/String;") => Op::Scalar(doc::ITEM, doc::STRING, true),
        (Array | ArrayImpl, "getInt", "(II)I") => Op::Scalar(doc::ITEM, doc::NUMBER, true),
        (Array | ArrayImpl, "getBoolean", "(IZ)Z") => Op::Scalar(doc::ITEM, doc::TRUE, true),
        (Array | ArrayImpl, "isNull", "(I)Z") => Op::Scalar(doc::ITEM, doc::NULL, false),
        (Structure, "getValue", "(Ljava/lang/String;)Ljakarta/json/JsonValue;") => Op::JsonAtPointer,
        (Array | ArrayImpl, "getValuesAs", "(Ljava/lang/Class;)Ljava/util/List;") => Op::JsonValues(false),
        (Array, "getValuesAs", "(Ljava/util/function/Function;)Ljava/util/List;") => Op::JsonValues(true),
        (String | StringImpl, "getChars", "()Ljava/lang/CharSequence;") => Op::Text(doc::STRING_VALUE, false),
        (String | Number, "equals", "(Ljava/lang/Object;)Z") => Op::Abstract,
        (String | Number, "hashCode", "()I") => Op::Abstract,
        (Value | Number, "toString", STRING) => Op::Abstract,
        (StringImpl, "equals", "(Ljava/lang/Object;)Z") => Op::JsonStringCompare(true),
        (StringImpl, "hashCode", "()I") => Op::JsonStringCompare(false),
        (String | StringImpl, "getString", STRING) => Op::Text(doc::STRING_VALUE, false),
        (Number | NumberImpl, "intValue", "()I") => Op::IntValue,
        (Number | NumberImpl, "intValueExact", "()I") => Op::ConvertNumber(doc::INT_EXACT),
        (Number | NumberImpl, "longValue", "()J") => Op::ConvertNumber(doc::LONG_VALUE),
        (Number | NumberImpl, "longValueExact", "()J") => Op::ConvertNumber(doc::LONG_EXACT),
        (Number | NumberImpl, "doubleValue", "()D") => Op::ConvertNumber(doc::DOUBLE_VALUE),
        (Number | NumberImpl, "bigDecimalValue", "()Ljava/math/BigDecimal;") => Op::BigJsonNumber(json_numbers::Value::Decimal),
        (Number | NumberImpl, "bigIntegerValue" | "bigIntegerValueExact", "()Ljava/math/BigInteger;") =>
            Op::BigJsonNumber(json_numbers::Value::Integer(name == "bigIntegerValueExact")),
        (Number | NumberImpl, "isIntegral", "()Z") => Op::Integral,
        (ObjectImpl | ArrayImpl | StringImpl | NumberImpl | Literal, "toString", STRING) => Op::Text(doc::SERIALIZE, false),
        (ValueType, "values", "()[Ljakarta/json/JsonValue$ValueType;") => Op::Values,
        (ValueType, "valueOf", "(Ljava/lang/String;)Ljakarta/json/JsonValue$ValueType;") => Op::ValueOf,
        (Factory | Builder, "<init>", "()V") => Op::ParserInit,
        (Factory, "newInstance", "()Ljavax/xml/parsers/DocumentBuilderFactory;") => Op::NewFactory(false, false, 8),
        (Factory, "newDefaultInstance", "()Ljavax/xml/parsers/DocumentBuilderFactory;") => Op::NewFactory(false, false, 9),
        (Factory, "newNSInstance" | "newDefaultNSInstance", "()Ljavax/xml/parsers/DocumentBuilderFactory;") => Op::NewFactory(true, false, 13),
        (Factory, "newInstance", "(Ljava/lang/String;Ljava/lang/ClassLoader;)Ljavax/xml/parsers/DocumentBuilderFactory;") => Op::NewFactory(false, true, 8),
        (Factory, "newNSInstance", "(Ljava/lang/String;Ljava/lang/ClassLoader;)Ljavax/xml/parsers/DocumentBuilderFactory;") => Op::NewFactory(true, true, 13),
        (Factory, "setExpandEntityReferences", "(Z)V") => Op::ExpandEntities(true),
        (Factory, "isExpandEntityReferences", "()Z") => Op::ExpandEntities(false),
        (Factory, "setXIncludeAware", "(Z)V") => Op::ParserSet(doc::PARSE_XINCLUDE),
        (Factory | Builder, "isXIncludeAware", "()Z") => Op::ParserGet(doc::PARSE_XINCLUDE),
        (Builder, "parse", "(Ljava/io/File;)Lorg/w3c/dom/Document;") => Op::ParseLocation(true),
        (Builder, "parse", "(Ljava/lang/String;)Lorg/w3c/dom/Document;") => Op::ParseLocation(false),
        (Factory, "getFeature", "(Ljava/lang/String;)Z") => Op::ParserFeature(false),
        (Factory, "setFeature", "(Ljava/lang/String;Z)V") => Op::ParserFeature(true),
        (Factory, "setValidating", "(Z)V") => Op::ParserSet(doc::PARSE_VALIDATING),
        (Factory | Builder, "isValidating", "()Z") => Op::ParserGet(doc::PARSE_VALIDATING),
        (Factory, "setIgnoringElementContentWhitespace", "(Z)V") => Op::ParserSet(doc::PARSE_SKIP_ELEMENT_SPACE),
        (Factory, "isIgnoringElementContentWhitespace", "()Z") => Op::ParserGet(doc::PARSE_SKIP_ELEMENT_SPACE),
        (Factory, "setAttribute", "(Ljava/lang/String;Ljava/lang/Object;)V") => Op::ParserAttribute(true),
        (Factory, "getAttribute", "(Ljava/lang/String;)Ljava/lang/Object;") => Op::ParserAttribute(false),
        (Factory, "setNamespaceAware", "(Z)V") => Op::ParserSet(doc::PARSE_NAMESPACES),
        (Factory | Builder, "isNamespaceAware", "()Z") => Op::ParserGet(doc::PARSE_NAMESPACES),
        (Factory, "setCoalescing", "(Z)V") => Op::ParserSet(doc::PARSE_COALESCE),
        (Factory, "isCoalescing", "()Z") => Op::ParserGet(doc::PARSE_COALESCE),
        (Factory, "setIgnoringComments", "(Z)V") => Op::ParserSet(doc::PARSE_SKIP_COMMENTS),
        (Factory, "isIgnoringComments", "()Z") => Op::ParserGet(doc::PARSE_SKIP_COMMENTS),
        (Factory, "newDocumentBuilder", "()Ljavax/xml/parsers/DocumentBuilder;") => Op::NewBuilder,
        (Builder, "parse", DOC_PARSE) => Op::Parse,
        (Factory, "setSchema", "(Ljavax/xml/validation/Schema;)V") => Op::BuilderSchema(true),
        (Factory | Builder, "getSchema", "()Ljavax/xml/validation/Schema;") => Op::BuilderSchema(false),
        (Builder, "setErrorHandler", "(Lorg/xml/sax/ErrorHandler;)V") => Op::BuilderErrors,
        (Builder, "setEntityResolver", "(Lorg/xml/sax/EntityResolver;)V") => Op::BuilderResolver(true),
        (Builder, "reset", "()V") => Op::BuilderResolver(false),

    }

    pub fn find(class: Class, name: &str, descriptor: &str) -> Option<Self> {
        if let Some(method) = json_provider::Method::find(class, name, descriptor) {
            return Some(Self {
                op: Op::JsonProvider(method),
                flags: method.flags(),
            });
        }
        let class = if class == JsonBackend { Json } else { class };
        if object_io::Checked::operation(class, name, descriptor).is_some() {
            return Some(Self {
                op: Op::Abstract,
                flags: PUBLIC | ABSTRACT,
            });
        }
        if let Some(method) = stax::Method::find(class, name, descriptor) {
            return Some(Self {
                op: Op::Stax(method),
                flags: method.flags(),
            });
        }
        if let Some(method) = sax::Method::find(class, name, descriptor) {
            return Some(Self {
                op: Op::Sax(method),
                flags: method.flags(class),
            });
        }
        if let Some(operation) = streams::Op::find(class, name, descriptor) {
            return Some(Self {
                op: Op::StreamIo(operation),
                flags: operation.flags(class),
            });
        }
        if let Some(method) = string_writer::Method::operation(class, name, descriptor) {
            return Some(Self {
                op: Op::StringWriter(method),
                flags: method.flags(),
            });
        }
        if let Some(method) = input_reader::Method::operation(class, name, descriptor) {
            return Some(Self {
                op: Op::InputReader(method),
                flags: PUBLIC,
            });
        }
        if let Some(method) = file_reader::Method::operation(class, name, descriptor) {
            return Some(Self {
                op: Op::FileReader(method),
                flags: PUBLIC,
            });
        }
        if let Some(method) = buffered_reader::Method::operation(class, name, descriptor) {
            return Some(Self {
                op: Op::BufferedReader(method),
                flags: method.flags(),
            });
        }
        if let Some(method) = filter_reader::Method::operation(class, name, descriptor) {
            return Some(Self {
                op: Op::Filter(method),
                flags: if class == FilterReader && name == "<init>" {
                    crate::java::classfile::PROTECTED
                } else {
                    PUBLIC
                },
            });
        }
        if let Some(method) = line_number_input::Method::operation(class, name, descriptor) {
            return Some(Self {
                op: Op::LineNumberInput(method),
                flags: PUBLIC,
            });
        }
        if let Some(method) = line_number_reader::Method::operation(class, name, descriptor) {
            return Some(Self {
                op: Op::LineNumberReader(method),
                flags: PUBLIC,
            });
        }
        if let Some(method) = string_buffer_input::Method::operation(class, name, descriptor) {
            return Some(Self {
                op: Op::StringBufferInput(method),
                flags: method.access(),
            });
        }
        if let Some(method) = pipe::Method::operation(class, name, descriptor) {
            return Some(Self {
                op: Op::Pipe(method),
                flags: method.access(class),
            });
        }
        if let Some(method) = stream_tokenizer::Method::operation(class, name, descriptor) {
            return Some(Self {
                op: Op::StreamTokenizer(method),
                flags: PUBLIC,
            });
        }
        if let Some(method) = reader_defaults::Method::operation(class, name, descriptor) {
            return Some(Self {
                op: Op::ReaderDefault(method),
                flags: PUBLIC,
            });
        }
        if let Some(method) = reader_values::Method::operation(class, name, descriptor) {
            return Some(Self {
                op: Op::ReaderValue(method),
                flags: method.flags(),
            });
        }
        if let Some(method) = reader_values::sequence::Method::operation(class, name, descriptor) {
            return Some(Self {
                op: Op::SequenceReader(method),
                flags: method.flags(),
            });
        }
        if let Some(operation) = validation::Op::operation(class, name, descriptor) {
            return Some(Self {
                op: Op::Validation(operation),
                flags: operation.flags(class),
            });
        }
        if let Some(operation) = transform::Op::find(class, name, descriptor) {
            return Some(Self {
                op: Op::Transform(operation),
                flags: operation.flags(class),
            });
        }
        let op = match Self::operation(class, name, descriptor) {
            Some(op) => op,
            None => dom::Op::find(class, name, descriptor)
                .map(Op::Dom)
                .or_else(|| builders::Op::find(class, name, descriptor).map(Op::BuildJson))
                .or_else(|| {
                    json_pointer::Method::operation(class, name, descriptor).map(Op::JsonPointer)
                })
                .or_else(|| {
                    json_merge_patch::Method::operation(class, name, descriptor)
                        .map(Op::JsonMergePatch)
                })
                .or_else(|| {
                    json_patch::Method::operation(class, name, descriptor).map(Op::JsonPatch)
                })
                .or_else(|| {
                    json_generator::Method::operation(class, name, descriptor)
                        .map(Op::JsonGenerator)
                })
                .or_else(|| {
                    json_factory::Method::operation(class, name, descriptor).map(Op::JsonFactory)
                })
                .or_else(|| {
                    json_builder_factory::Method::operation(class, name, descriptor)
                        .map(Op::JsonBuilderFactory)
                })
                .or_else(|| {
                    json_numbers::Method::operation(class, name, descriptor)
                        .map(Op::JsonNumberMethod)
                })
                .or_else(|| {
                    json_document::Method::operation(class, name, descriptor).map(Op::JsonDocument)
                })
                .or_else(|| {
                    json_parser::Method::find(class, name, descriptor).map(Op::JsonParser)
                })?,
        };
        let default = matches!(op, Op::As(_) | Op::JsonAtPointer | Op::JsonValues(true))
            || matches!(op, Op::JsonParser(method) if method.is_default())
            || matches!(op, Op::JsonDocument(method) if method.is_default())
            || matches!(op, Op::JsonBuilderFactory(method) if method.is_default())
            || matches!(op, Op::JsonNumberMethod(method) if method.is_default())
            || matches!(op, Op::BuildJson(operation) if operation.has_default());
        let flags = if matches!(op, Op::ParserInit | Op::ReaderInit(_) | Op::CharsetProviderInit) {
            crate::java::classfile::PROTECTED
        } else if class == DOMImplementationRegistry && name == "newInstance"
            || matches!(op, Op::NewFactory(..) | Op::Values | Op::ValueOf)
            || matches!(op, Op::BuildJson(operation) if operation.is_static())
            || matches!(op, Op::JsonPointer(method) if method.is_static())
            || matches!(op, Op::JsonMergePatch(method) if method.is_static())
            || matches!(op, Op::JsonPatch(method) if method.is_static())
            || matches!(op, Op::JsonGenerator(method) if method.is_static())
            || matches!(op, Op::JsonFactory(method) if method.is_static())
            || matches!(op, Op::JsonParser(method) if method.is_static())
            || matches!(op, Op::JsonDocument(method) if method.is_static())
            || matches!(op, Op::JsonBuilderFactory(method) if method.is_static())
        {
            PUBLIC | STATIC
        } else if matches!(op, Op::Abstract) || class.access() & INTERFACE != 0 && !default {
            PUBLIC | ABSTRACT
        } else {
            PUBLIC
        };
        Some(Self { op, flags })
    }

    pub fn access(self, release: u16) -> u16 {
        if release == 21 && matches!(self.op, Op::StreamIo(streams::Op::WriteTo)) {
            self.flags & !crate::java::classfile::SYNCHRONIZED
        } else {
            self.flags
        }
    }

    pub fn since(self) -> u16 {
        match self.op {
            Op::StreamIo(operation) => operation.since(),
            Op::ReaderDefault(operation) => operation.since(),
            Op::ArrayReader(array_reader::Op::ReadBuffer)
            | Op::InputReader(input_reader::Method::ReadBuffer) => 17,
            Op::ReaderValue(operation) => operation.since(),
            Op::FileReader(operation) => operation.since(),
            Op::SequenceReader(_) => 24,
            Op::NewFactory(_, _, release) => release,
            Op::Validation(validation::Op::Factory(true)) => 9,
            Op::Transform(operation) => operation.since(),
            Op::Sax(operation) => operation.since(),
            Op::Stax(operation) => operation.since(),
            _ => 8,
        }
    }

    pub fn signatures(class: Class) -> impl Iterator<Item = (&'static str, &'static str)> {
        let provider_owner = class;
        let class = if class == JsonBackend { Json } else { class };
        Self::operation_signatures(class)
            .chain(object_io::Checked::operation_signatures(class))
            .chain(dom::Op::operation_signatures(class))
            .chain(validation::Op::operation_signatures(class))
            .chain(transform::Op::operation_signatures(class))
            .chain(streams::Op::operation_signatures(class))
            .chain(string_writer::Method::operation_signatures(class))
            .chain(input_reader::Method::operation_signatures(class))
            .chain(file_reader::Method::operation_signatures(class))
            .chain(buffered_reader::Method::operation_signatures(class))
            .chain(line_number_input::Method::operation_signatures(class))
            .chain(line_number_reader::Method::operation_signatures(class))
            .chain(filter_reader::Method::operation_signatures(class))
            .chain(string_buffer_input::Method::operation_signatures(class))
            .chain(pipe::Method::operation_signatures(class))
            .chain(stream_tokenizer::Method::operation_signatures(class))
            .chain(reader_defaults::Method::operation_signatures(class))
            .chain(reader_values::Method::operation_signatures(class))
            .chain(reader_values::sequence_signatures(class))
            .chain(builders::Op::operation_signatures(class))
            .chain(json_pointer::Method::operation_signatures(class))
            .chain(json_merge_patch::Method::operation_signatures(class))
            .chain(json_patch::Method::operation_signatures(class))
            .chain(json_generator::Method::operation_signatures(class))
            .chain(json_factory::Method::operation_signatures(class))
            .chain(json_document::Method::operation_signatures(class))
            .chain(json_provider::Method::signatures(provider_owner))
            .chain(json_builder_factory::Method::operation_signatures(class))
            .chain(json_numbers::Method::operation_signatures(class))
            .chain(json_parser::Method::signatures(class))
            .chain(sax::Method::operation_signatures(class))
            .chain(sax::Method::attributes_signatures(class))
            .chain(sax::Method::exception_signatures(class))
            .chain(sax::Method::legacy_signatures(class))
            .chain(stax::Method::operation_signatures(class))
            .chain(stax::Method::qname_signatures(class))
    }

    pub fn emit<R: Read + Seek>(
        self,
        class: u32,
        owner: Class,
        linker: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        if let Op::JsonProvider(json_provider::Method::Facade(name, descriptor)) = self.op
            && !linker.classes.can_configure_json_provider()
        {
            json_provider::require_default(class, linker, &mut code)?;
            return Self::find(JsonBackend, name, descriptor)
                .expect("built-in JSON operation")
                .emit(class, JsonBackend, linker, code);
        }
        let mut locals = Vec::new();
        match self.op {
            Op::Sax(method) => locals.extend(method.emit(class, owner, linker, &mut code)?),
            Op::Stax(method) => locals.extend(method.emit(class, linker, &mut code)?),
            Op::Validation(operation) => {
                locals.extend(operation.emit(class, owner, linker, &mut code)?)
            }
            Op::Transform(operation) => {
                locals.extend(operation.emit(class, owner, linker, &mut code)?)
            }
            Op::StreamIo(operation) => locals.extend(operation.emit(class, linker, &mut code)?),
            Op::StringWriter(method) => locals.extend(method.emit(class, linker, &mut code)?),

            Op::BuildJson(operation) if owner.access() & INTERFACE != 0 => {
                operation.emit_default(linker, &mut code)?;
            }
            Op::BuildJson(operation) => locals.extend(operation.emit(class, linker, &mut code)?),
            Op::JsonAtPointer => json_values::pointer(linker, &mut code)?,
            Op::JsonMap(method) => locals.extend(json_map::view(class, method, linker, &mut code)?),
            Op::JsonMapComparison(method) => return method.emit(class, linker, code),
            Op::JsonListMethod(name, descriptor) => {
                json_values::list_method(name, descriptor, linker, &mut code)?;
            }
            Op::JsonValues(map) => locals.extend(json_values::values(map, linker, &mut code)?),
            Op::JsonStringCompare(equals) => {
                json_values::string_compare(equals, linker, &mut code)?
            }
            Op::JsonPointer(method) => locals.extend(method.emit(class, linker, &mut code)?),
            Op::JsonMergePatch(method) => locals.extend(method.emit(class, linker, &mut code)?),
            Op::JsonPatch(method) => locals.extend(method.emit(class, linker, &mut code)?),
            Op::JsonGenerator(method) => locals.extend(method.emit(class, linker, &mut code)?),
            Op::JsonFactory(method) => locals.extend(method.emit(class, linker, &mut code)?),
            Op::JsonDocument(method) => locals.extend(method.emit(class, linker, &mut code)?),
            Op::JsonProvider(method) => locals.extend(method.emit(class, linker, &mut code)?),
            Op::JsonBuilderFactory(method) => locals.extend(method.emit(class, linker, &mut code)?),
            Op::JsonParser(method) => locals.extend(method.emit(class, linker, &mut code)?),
            Op::JsonNumberMethod(method) => locals.extend(method.emit(class, linker, &mut code)?),
            Op::BigJsonNumber(operation) => {
                locals.extend(operation.emit(class, linker, &mut code)?)
            }
            Op::Dom(operation) => locals.extend(operation.emit(class, owner, linker, &mut code)?),
            Op::Abstract => code.push(W::Unreachable),
            Op::CharsetProviderInit => {}
            Op::ReaderInit(lock) => {
                if lock {
                    nonnull(1, linker, &mut code);
                }
                set_reader_lock(class, u32::from(lock), &mut code);
            }
            Op::ReaderReadOne => {
                let chars = linker.classes.load("[C")?;
                let read = virtual_call(
                    Builtin::Document(CharacterReader),
                    "read",
                    "([CII)I",
                    linker,
                )?;
                code.extend([
                    W::LocalGet(0),
                    W::I32Const(1),
                    W::ArrayNewDefault(chars),
                    W::LocalTee(1),
                    W::I32Const(0),
                    W::I32Const(1),
                    W::Call(read),
                    W::I32Const(-1),
                    W::I32Eq,
                    W::If(BlockType::Result(ValType::I32)),
                    W::I32Const(-1),
                    W::Else,
                    W::LocalGet(1),
                    cast(chars),
                    W::I32Const(0),
                    W::ArrayGetU(chars),
                    W::End,
                ]);
                locals.push(PAYLOAD);
            }
            Op::ReaderReadArray => {
                nonnull(1, linker, &mut code);
                let chars = linker.classes.load("[C")?;
                let read = virtual_call(
                    Builtin::Document(CharacterReader),
                    "read",
                    "([CII)I",
                    linker,
                )?;
                code.extend([
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::I32Const(0),
                    W::LocalGet(1),
                    cast(chars),
                    W::ArrayLen,
                    W::Call(read),
                ]);
            }
            Op::StringReaderInit => {
                nonnull(1, linker, &mut code);
                set_reader_lock(class, 0, &mut code);
                code.extend([W::LocalGet(0), cast(class)]);
                code.extend(standard::text(
                    1,
                    linker.runtime_string(),
                    linker.classes.load("[C")?,
                ));
                code.push(W::StructSet {
                    struct_type_index: class,
                    field_index: READER_FIELDS,
                });
            }
            Op::StringReaderRead => {
                let body = code.len();
                string_reader_range(class, None, linker, &mut code)?;
                locals.extend(input_reader::synchronize(
                    body,
                    4,
                    Some(ValType::I32),
                    vec![PAYLOAD, ValType::I32, ValType::I32],
                    reader_lock(class),
                    linker,
                    &mut code,
                ));
            }
            Op::ArrayReader(operation) => {
                locals.extend(operation.emit(class, linker, &mut code)?);
            }
            Op::InputReader(method) => {
                locals.extend(method.emit(class, linker, &mut code)?);
            }
            Op::FileReader(method) => {
                locals.extend(method.emit(class, linker, &mut code)?);
            }
            Op::BufferedReader(method) => {
                locals.extend(method.emit(class, linker, &mut code)?);
            }
            Op::Filter(method) => locals.extend(method.emit(class, owner, linker, &mut code)?),
            Op::LineNumberInput(method) => return method.emit(class, linker, code),
            Op::LineNumberReader(method) => {
                locals.extend(method.emit(class, linker, &mut code)?);
            }
            Op::StringBufferInput(method) => {
                method.emit(class, linker, &mut code)?;
            }
            Op::Pipe(method) => {
                locals.extend(method.emit(class, owner, linker, &mut code)?);
            }
            Op::StreamTokenizer(method) => {
                locals.extend(method.emit(class, linker, &mut code)?);
            }
            Op::ReaderDefault(method) => {
                locals.extend(method.emit(class, linker, &mut code)?);
            }
            Op::ReaderValue(method) => {
                locals.extend(method.emit(class, linker, &mut code)?);
            }
            Op::SequenceReader(method) => {
                locals.extend(method.emit(class, linker, &mut code)?);
            }
            Op::ReaderReady => code.push(W::I32Const(0)),
            Op::StringReaderReady => {
                let body = code.len();
                field(class, READER_FIELDS, 0, &mut code);
                code.extend([W::RefIsNull, W::If(BlockType::Empty)]);
                let exception = linker.exception(Builtin::IOException);
                exceptions::throw_new_with_message(
                    exception,
                    W::Call(super::concat::word("Stream closed", linker)),
                    &mut code,
                );
                code.extend([W::End, W::I32Const(1)]);
                locals.extend(input_reader::synchronize(
                    body,
                    1,
                    Some(ValType::I32),
                    Vec::new(),
                    reader_lock(class),
                    linker,
                    &mut code,
                ));
            }
            Op::StringReaderClose => {
                let body = code.len();
                code.extend([
                    W::LocalGet(0),
                    cast(class),
                    W::RefNull(RefType::EQREF.heap_type),
                    W::StructSet {
                        struct_type_index: class,
                        field_index: READER_FIELDS,
                    },
                ]);
                if owner != CharArrayReader || linker.classes.target_release() > 8 {
                    locals.extend(input_reader::synchronize(
                        body,
                        1,
                        None,
                        Vec::new(),
                        reader_lock(class),
                        linker,
                        &mut code,
                    ));
                }
            }
            Op::Parse => {
                nonnull_with(1, Builtin::IllegalArgumentException, linker, &mut code);
                locals.extend(transform::parse_input(class, false, false, linker, &mut code)?);
            }
            Op::BuilderSchema(false) => field(class, if owner == Factory { 1 } else { 2 }, 0, &mut code),
            Op::BuilderSchema(true) | Op::BuilderErrors => {
                code.extend([W::LocalGet(0), cast(class), W::LocalGet(1),
                    streams::store(class, if owner == Factory { 1 } else { 3 })]);
            }
            Op::BuilderResolver(set) => {
                if !set {
                    code.extend([W::LocalGet(0), cast(class), W::RefNull(RefType::EQREF.heap_type), streams::store(class, 3)]);
                }
                code.extend([W::LocalGet(0), cast(class),
                    if set { W::LocalGet(1) } else { W::RefNull(RefType::EQREF.heap_type) },
                    W::StructSet { struct_type_index: class, field_index: 1 }]);
            }
            Op::ParserInit => {}
            Op::NewFactory(namespace, named, _) => {
                if named {
                    parser_provider(Factory, linker, &mut code);
                }
                code.extend([
                    W::I32Const(i32::from(namespace)),
                    W::RefNull(RefType::EQREF.heap_type),
                    W::RefNull(RefType::EQREF.heap_type),
                    W::StructNew(instance(Factory, linker)),
                ]);
            }
            Op::ParseLocation(file) => {
                nonnull_with(1, Builtin::IllegalArgumentException, linker, &mut code);
                code.extend([W::LocalGet(0), W::RefNull(RefType::EQREF.heap_type),
                    W::RefNull(RefType::EQREF.heap_type), W::LocalGet(1)]);
                if file {
                    code.extend([
                        W::Call(virtual_call(Builtin::File, "toURI", "()Ljava/net/URI;", linker)?),
                        W::Call(virtual_call(Builtin::Http(super::http::Class::Uri),
                            "toASCIIString", "()Ljava/lang/String;", linker)?),
                    ]);
                }
                code.extend([
                    W::RefNull(RefType::EQREF.heap_type), W::RefNull(RefType::EQREF.heap_type),
                    W::StructNew(instance(InputSource, linker)),
                    W::Call(virtual_call(Builtin::Document(Builder), "parse",
                        "(Lorg/xml/sax/InputSource;)Lorg/w3c/dom/Document;", linker)?),
                ]);
            }
            Op::ExpandEntities(set) => {
                if set {
                    code.extend([W::LocalGet(1), W::I32Eqz, W::LocalSet(1)]);
                }
                parser_flag(class, doc::PARSE_PRESERVE_ENTITIES, set.then_some(1), &mut code);
                if !set {
                    code.push(W::I32Eqz);
                }
            }
            Op::ParserSet(flag) => parser_flag(class, flag, Some(1), &mut code),
            Op::ParserGet(flag) => parser_flag(class, flag, None, &mut code),
            Op::ParserAttribute(set) => {
                nonnull(1, linker, &mut code);
                code.extend([
                    W::LocalGet(1),
                    W::Call(super::concat::word(
                        "http://java.sun.com/xml/jaxp/properties/schemaLanguage", linker,
                    )),
                    W::Call(linker.string_equals()),
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                ]);
                throw(Builtin::IllegalArgumentException, linker, &mut code);
                code.push(W::End);
                if set {
                    code.extend([
                        W::LocalGet(0),
                        cast(class),
                        W::LocalGet(2),
                        W::StructSet { struct_type_index: class, field_index: 2 },
                    ]);
                } else {
                    field(class, 2, 0, &mut code);
                }
            }
            Op::ParserFeature(set) => {
                nonnull(1, linker, &mut code);
                for (key, flag, invert) in [
                    ("http://xml.org/sax/features/validation", doc::PARSE_VALIDATING, false),
                    (
                        "http://apache.org/xml/features/dom/include-ignorable-whitespace",
                        doc::PARSE_SKIP_ELEMENT_SPACE,
                        true,
                    ),
                    (
                        "http://xml.org/sax/features/namespaces",
                        doc::PARSE_NAMESPACES,
                        false,
                    ),
                    (
                        "http://apache.org/xml/features/include-comments",
                        doc::PARSE_SKIP_COMMENTS,
                        true,
                    ),
                    (
                        "http://apache.org/xml/features/create-cdata-nodes",
                        doc::PARSE_COALESCE,
                        true,
                    ),
                ] {
                    code.extend([
                        W::LocalGet(1),
                        W::Call(super::concat::word(key, linker)),
                        W::Call(linker.string_equals()),
                        W::If(BlockType::Empty),
                    ]);
                    if invert && set {
                        code.extend([W::LocalGet(2), W::I32Eqz, W::LocalSet(2)]);
                    }
                    parser_flag(class, flag, set.then_some(2), &mut code);
                    if invert && !set {
                        code.push(W::I32Eqz);
                    }
                    code.extend([W::Return, W::End]);
                }
                throw(Builtin::Document(ParserConfigError), linker, &mut code);
            }
            Op::NewBuilder => {
                // JAXP disallows combining a Schema with the legacy schema language.
                field(class, 1, 0, &mut code);
                code.push(W::RefIsNull);
                field(class, 2, 0, &mut code);
                code.extend([W::RefIsNull, W::I32Or, W::I32Eqz, W::If(BlockType::Empty)]);
                throw(Builtin::Document(ParserConfigError), linker, &mut code);
                code.push(W::End);

                field(class, 0, 0, &mut code);
                code.push(W::RefNull(RefType::EQREF.heap_type));
                field(class, 1, 0, &mut code);
                code.extend([W::RefNull(RefType::EQREF.heap_type), W::StructNew(instance(Builder, linker))]);
            }
            Op::As(kind) => {
                let implementation = instance(
                    if kind == doc::OBJECT {
                        ObjectImpl
                    } else {
                        ArrayImpl
                    },
                    linker,
                );
                code.extend([
                    W::LocalGet(0),
                    W::RefTestNonNull(wasm_encoder::HeapType::Concrete(implementation)),
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                ]);
                throw(Builtin::ClassCastException, linker, &mut code);
                code.extend([W::End, W::LocalGet(0)]);
            }
            Op::Kind => {
                let builtin = Builtin::Document(ValueType);
                let owner_id = linker.classes.load_builtin(builtin);
                code.push(W::Call(linker.initialize(owner_id)));
                let fixed = match owner {
                    ObjectImpl => Some("OBJECT"),
                    ArrayImpl => Some("ARRAY"),
                    StringImpl => Some("STRING"),
                    NumberImpl => Some("NUMBER"),
                    _ => None,
                };
                if let Some(name) = fixed {
                    code.push(W::GlobalGet(linker.object_constant(builtin, name).index));
                } else {
                    field(class, 0, 0, &mut code);
                    code.extend([
                        W::RefAsNonNull,
                        W::I32Const(doc::NODE_TYPE),
                        W::Call(linker.import(Import::DocumentInt)),
                        W::LocalSet(1),
                    ]);
                    locals.push(ValType::I32);
                    for (kind, name) in [(doc::TRUE, "TRUE"), (doc::FALSE, "FALSE")] {
                        code.extend([
                            W::LocalGet(1),
                            W::I32Const(kind),
                            W::I32Eq,
                            W::If(BlockType::Empty),
                            W::GlobalGet(linker.object_constant(builtin, name).index),
                            W::Return,
                            W::End,
                        ]);
                    }
                    code.push(W::GlobalGet(linker.object_constant(builtin, "NULL").index));
                }
            }
            Op::Values => enums::values(Builtin::Document(ValueType), linker, &mut code)?,
            Op::ValueOf => enums::value_of(Builtin::Document(ValueType), linker, &mut code),
            Op::Size | Op::Empty | Op::IntValue | Op::Integral => {
                let op = match self.op {
                    Op::IntValue => doc::INT_VALUE,
                    Op::Integral => doc::INTEGRAL,
                    _ => doc::SIZE,
                };
                if owner == NumberImpl {
                    json_numbers::prepare_handle(0, linker, &mut code)?;
                }
                field(class, 0, 0, &mut code);
                code.extend([
                    W::RefAsNonNull,
                    W::I32Const(op),
                    W::Call(linker.import(Import::DocumentInt)),
                ]);
                if matches!(self.op, Op::Empty) {
                    code.push(W::I32Eqz);
                }
            }
            Op::ConvertNumber(op) => {
                if owner == NumberImpl {
                    json_numbers::prepare_handle(0, linker, &mut code)?;
                }
                field(class, 0, 0, &mut code);
                code.extend([
                    W::RefAsNonNull,
                    W::I32Const(op),
                    W::Call(linker.import(Import::DocumentNumber)),
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                ]);
                throw(Builtin::ArithmeticException, linker, &mut code);
                code.push(W::End);
                match op {
                    doc::INT_EXACT => code.push(W::I32WrapI64),
                    doc::DOUBLE_VALUE => code.push(W::F64ReinterpretI64),
                    _ => {}
                }
            }
            Op::Text(op, argument) => {
                if matches!(owner, ObjectImpl | ArrayImpl) {
                    json_references::materialized_handle(0, linker, &mut code)?;
                } else {
                    if owner == NumberImpl {
                        json_numbers::prepare_handle(0, linker, &mut code)?;
                    }
                    field(class, 0, 0, &mut code);
                }
                text(op, argument, linker, &mut code)?;
                locals.push(PAYLOAD);
            }
            Op::Sub(op, expected) | Op::Scalar(op, expected, _) => {
                const DEFAULT: u32 = 2;
                let scalar = matches!(self.op, Op::Scalar(_, _, _));
                let has_default = matches!(self.op, Op::Scalar(_, _, true));
                let arg = matches!(op, doc::MEMBER | doc::ITEM);
                let kind = 1 + u32::from(arg) + u32::from(has_default);
                let handle = kind + 1;
                locals.extend([ValType::I32, EXTERN]);
                if scalar && expected == doc::STRING {
                    locals.push(PAYLOAD);
                }
                field(class, 0, 0, &mut code);
                code.extend([W::RefAsNonNull, W::I32Const(op)]);
                if op == doc::MEMBER {
                    if expected == 0 || has_default {
                        let string = linker.runtime_string();
                        code.extend([
                            W::LocalGet(1),
                            W::RefTestNonNull(wasm_encoder::HeapType::Concrete(string)),
                            W::I32Eqz,
                            W::If(BlockType::Empty),
                        ]);
                        code.push(if has_default {
                            W::LocalGet(DEFAULT)
                        } else if scalar {
                            W::I32Const(0)
                        } else {
                            W::RefNull(RefType::EQREF.heap_type)
                        });
                        code.extend([W::Return, W::End]);
                    } else {
                        nonnull(1, linker, &mut code);
                    }
                    code.extend(standard::text(
                        1,
                        linker.runtime_string(),
                        linker.classes.load("[C")?,
                    ));
                } else {
                    code.push(W::RefNull(wasm_encoder::HeapType::Abstract {
                        shared: false,
                        ty: wasm_encoder::AbstractHeapType::Array,
                    }));
                }
                code.push(if op == doc::ITEM {
                    W::LocalGet(1)
                } else {
                    W::I32Const(0)
                });
                code.extend([
                    W::Call(linker.import(Import::DocumentNode)),
                    W::LocalSet(handle),
                    W::LocalSet(kind),
                ]);
                if !has_default && (op == doc::ITEM || scalar && expected != 0) {
                    code.extend([W::LocalGet(kind), W::I32Eqz, W::If(BlockType::Empty)]);
                    throw(
                        if op == doc::ITEM {
                            Builtin::IndexOutOfBoundsException
                        } else {
                            Builtin::NullPointerException
                        },
                        linker,
                        &mut code,
                    );
                    code.push(W::End);
                }
                if expected != 0 && !(scalar && expected == doc::NULL) {
                    code.extend([W::LocalGet(kind), W::I32Const(expected), W::I32Ne]);
                    if expected == doc::TRUE || !has_default {
                        code.extend([
                            W::LocalGet(kind),
                            W::I32Const(if expected == doc::TRUE { doc::FALSE } else { 0 }),
                            W::I32Ne,
                            W::I32And,
                        ]);
                    }
                    code.push(W::If(BlockType::Empty));
                    if has_default {
                        code.extend([W::LocalGet(DEFAULT), W::Return]);
                    } else {
                        throw(Builtin::ClassCastException, linker, &mut code);
                    }
                    code.push(W::End);
                }
                if matches!(owner, ObjectImpl | ArrayImpl) && (!scalar || expected == doc::NUMBER) {
                    let retained = handle + 1;
                    locals.push(PAYLOAD);
                    json_references::find(class, handle, linker, &mut code);
                    code.extend([
                        W::LocalTee(retained),
                        W::RefIsNull,
                        W::I32Eqz,
                        W::If(BlockType::Empty),
                    ]);
                    let default_on_error = scalar && has_default && op == doc::ITEM;
                    if default_on_error {
                        exceptions::open_catch(&mut code);
                    }
                    code.push(W::LocalGet(retained));
                    if scalar {
                        code.push(W::Call(virtual_call(
                            Builtin::Document(Number),
                            "intValue",
                            "()I",
                            linker,
                        )?));
                    }
                    code.push(W::Return);
                    if default_on_error {
                        exceptions::close_catch(&mut code);
                        code.push(W::LocalTee(retained));
                        let exception = linker.classes.load_builtin(Builtin::Exception);
                        linker.type_test(exception, &mut code);
                        code.extend([
                            W::If(BlockType::Empty),
                            W::LocalGet(DEFAULT),
                            W::Return,
                            W::End,
                            W::LocalGet(retained),
                            W::Throw(exceptions::TAG),
                        ]);
                    }
                    code.push(W::End);
                }
                if !scalar {
                    wrap(kind, handle, linker, &mut code);
                } else {
                    match expected {
                        doc::STRING => {
                            code.push(W::LocalGet(handle));
                            text_at(doc::STRING_VALUE, false, handle + 1, linker, &mut code)?;
                        }
                        doc::NUMBER => code.extend([
                            W::LocalGet(handle),
                            W::RefAsNonNull,
                            W::I32Const(doc::INT_VALUE),
                            W::Call(linker.import(Import::DocumentInt)),
                        ]),
                        doc::TRUE | doc::NULL => {
                            code.extend([W::LocalGet(kind), W::I32Const(expected), W::I32Eq])
                        }
                        _ => code.extend([W::LocalGet(kind), W::I32Const(0), W::I32Ne]),
                    }
                }
            }
        }
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}

fn instance<R: Read + Seek>(class: Class, linker: &mut Linker<R>) -> u32 {
    linker.builtin_instance(Builtin::Document(class))
}

pub(super) fn cast(class: u32) -> W<'static> {
    W::RefCastNonNull(wasm_encoder::HeapType::Concrete(class))
}

pub(super) fn field(class: u32, index: u32, local: u32, code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalGet(local),
        cast(class),
        W::StructGet {
            struct_type_index: class,
            field_index: index,
        },
    ]);
}

fn set_flag(class: u32, value: i32, code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalGet(0),
        cast(class),
        W::I32Const(value),
        W::StructSet {
            struct_type_index: class,
            field_index: 1,
        },
    ]);
}

pub(super) fn throw<R: Read + Seek>(
    class: Builtin,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.extend(exceptions::throw_new(linker.exception(class)));
}

pub(super) fn nonnull<R: Read + Seek>(
    local: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    nonnull_with(local, Builtin::NullPointerException, linker, code);
}

pub(super) fn nonnull_with<R: Read + Seek>(
    local: u32,
    error: Builtin,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.extend([W::LocalGet(local), W::RefIsNull, W::If(BlockType::Empty)]);
    throw(error, linker, code);
    code.push(W::End);
}

fn exception_constructor<R: Read + Seek>(
    from: u32,
    parent: Builtin,
    descriptor: &str,
    linker: &mut Linker<R>,
) -> Result<u32> {
    let target = MethodRef {
        class: parent.name().into(),
        name: "<init>".into(),
        descriptor: descriptor.into(),
    };
    let parent = linker.classes.load_builtin(parent);
    linker
        .construct(from, &target, parent, from)?
        .ok_or_else(|| anyhow::anyhow!("missing XML exception constructor {descriptor}"))
}

pub(super) fn virtual_call<R: Read + Seek>(
    class: Builtin,
    name: &str,
    descriptor: &str,
    linker: &mut Linker<R>,
) -> Result<u32> {
    virtual_call_from(0, class, name, descriptor, linker)
}

// For non-public classes and protected SPI methods the JVM verifies access
// from the declaring caller, even when an application override is public.
pub(super) fn virtual_call_from<R: Read + Seek>(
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
    Ok(linker.virtual_call(caller, &method, class.is_interface())?.0)
}

pub(super) fn read_stream<R: Read + Seek>(
    input: u32,
    array: u32,
    characters: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let stream = if characters { Builtin::Document(CharacterReader) } else { Builtin::InputStream };
    read_stream_from(input, array, stream, linker, code)
}

pub(super) fn read_stream_from<R: Read + Seek>(
    input: u32,
    array: u32,
    stream: Builtin,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    const SIZE: i32 = 16 * 1024;
    let characters = stream == Builtin::Document(CharacterReader);
    let (array_type, descriptor) = if characters {
        ("[C", "([CII)I")
    } else {
        ("[B", "([BII)I")
    };
    let array_type = linker.classes.load(array_type)?;
    let (buffer, count) = (array + 1, array + 2);
    let read = virtual_call(stream, "read", descriptor, linker)?;
    code.extend([
        W::I32Const(SIZE),
        W::ArrayNewDefault(array_type),
        W::LocalSet(array),
        W::I32Const(i32::from(characters)),
        W::Call(linker.import(Import::DocumentBuffer)),
        W::LocalSet(buffer),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(input),
        W::LocalGet(array),
        W::I32Const(0),
        W::I32Const(SIZE),
        W::Call(read),
        W::LocalTee(count),
        W::I32Const(0),
        W::I32LeS,
        W::BrIf(1),
        W::LocalGet(buffer),
        W::RefAsNonNull,
        W::LocalGet(array),
        cast(array_type),
        W::LocalGet(count),
        W::Call(linker.import(Import::DocumentAppend)),
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(buffer),
        W::RefAsNonNull,
    ]);
    Ok(())
}

fn string_reader_range<R: Read + Seek>(
    class: u32,
    limit: Option<u32>,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    const SOURCE: u32 = 4;
    const POSITION: u32 = 5;
    const COUNT: u32 = 6;
    let chars = linker.classes.load("[C")?;
    field(class, READER_FIELDS, 0, code);
    code.push(W::LocalSet(SOURCE));
    array_reader::ensure_open(SOURCE, linker, code);
    nonnull(1, linker, code);
    code.extend([
        W::LocalGet(1),
        cast(chars),
        W::ArrayLen,
        W::LocalTee(COUNT),
        W::LocalGet(2),
        W::I32LtU,
        W::LocalGet(COUNT),
        W::LocalGet(2),
        W::I32Sub,
        W::LocalGet(3),
        W::I32LtU,
        W::I32Or,
        W::If(BlockType::Empty),
    ]);
    throw(Builtin::IndexOutOfBoundsException, linker, code);
    code.extend([
        W::End,
        W::LocalGet(3),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::Return,
        W::End,
    ]);
    field(class, READER_FIELDS + 1, 0, code);
    code.push(W::LocalSet(POSITION));
    if let Some(limit) = limit {
        field(class, limit, 0, code);
    } else {
        code.extend([W::LocalGet(SOURCE), cast(chars), W::ArrayLen]);
    }
    code.extend([
        W::LocalGet(POSITION),
        W::I32Sub,
        W::LocalTee(COUNT),
        W::I32Const(0),
        W::I32LeS,
        W::If(BlockType::Empty),
        W::I32Const(-1),
        W::Return,
        W::End,
        W::LocalGet(COUNT),
        W::LocalGet(3),
        W::LocalGet(COUNT),
        W::LocalGet(3),
        W::I32LtU,
        W::Select,
        W::LocalSet(COUNT),
    ]);
    if limit.is_some() {
        // A CharArrayReader subclass can replace buf independently of count.
        code.extend([W::LocalGet(SOURCE), cast(chars), W::ArrayLen, W::LocalSet(3)]);
        super::resource::check_buffer(POSITION, COUNT, 3,
            linker.exception(Builtin::ArrayIndexOutOfBoundsException), code);
    }
    code.extend([
        W::LocalGet(1),
        cast(chars),
        W::LocalGet(2),
        W::LocalGet(SOURCE),
        cast(chars),
        W::LocalGet(POSITION),
        W::LocalGet(COUNT),
        W::ArrayCopy {
            array_type_index_dst: chars,
            array_type_index_src: chars,
        },
        W::LocalGet(0),
        cast(class),
        W::LocalGet(POSITION),
        W::LocalGet(COUNT),
        W::I32Add,
        W::StructSet {
            struct_type_index: class,
            field_index: READER_FIELDS + 1,
        },
        W::LocalGet(COUNT),
    ]);
    Ok(())
}

fn reader_lock(class: u32) -> [W<'static>; 3] {
    [
        W::LocalGet(0),
        cast(class),
        W::StructGet {
            struct_type_index: class,
            field_index: READER_LOCK,
        },
    ]
}

fn set_reader_lock(class: u32, lock: u32, code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalGet(0),
        cast(class),
        W::LocalGet(lock),
        W::StructSet {
            struct_type_index: class,
            field_index: READER_LOCK,
        },
    ]);
}

fn wrap<R: Read + Seek>(
    kind: u32,
    handle: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    wrap_with_carrier(kind, handle, None, linker, code);
}

fn wrap_with_carrier<R: Read + Seek>(
    kind: u32,
    handle: u32,
    cells: Option<u32>,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let classes = [
        (doc::OBJECT, ObjectImpl),
        (doc::ARRAY, ArrayImpl),
        (doc::STRING, StringImpl),
        (doc::NUMBER, NumberImpl),
    ];
    for (tag, class) in classes {
        code.extend([
            W::LocalGet(kind),
            W::I32Const(tag),
            W::I32Eq,
            W::If(BlockType::Empty),
            W::LocalGet(handle),
        ]);
        if class == NumberImpl {
            code.extend([
                W::RefNull(RefType::EQREF.heap_type),
                W::RefNull(RefType::EQREF.heap_type),
                W::I32Const(0),
            ]);
        } else if matches!(class, ObjectImpl | ArrayImpl) {
            code.push(cells.map_or(W::RefNull(RefType::EQREF.heap_type), W::LocalGet));
        }
        code.extend([W::StructNew(instance(class, linker)), W::Return, W::End]);
    }
    let builtin = Builtin::Document(Value);
    for (tag, name) in [
        (doc::TRUE, "TRUE"),
        (doc::FALSE, "FALSE"),
        (doc::NULL, "NULL"),
    ] {
        let constant = linker.object_constant(builtin, name);
        code.extend([
            W::LocalGet(kind),
            W::I32Const(tag),
            W::I32Eq,
            W::If(BlockType::Empty),
            W::Call(linker.initialize(constant.owner)),
            W::GlobalGet(constant.index),
            W::Return,
            W::End,
        ]);
    }
    code.push(W::RefNull(RefType::EQREF.heap_type));
}

fn text<R: Read + Seek>(
    op: i32,
    argument: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    text_at(op, argument, if argument { 2 } else { 1 }, linker, code)
}

fn text_at<R: Read + Seek>(
    op: i32,
    argument: bool,
    result: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let string = linker.runtime_string();
    let chars = linker.classes.load("[C")?;
    code.extend([W::RefAsNonNull, W::I32Const(op)]);
    if argument {
        nonnull(1, linker, code);
        code.extend(standard::text(1, string, chars));
    } else {
        code.push(W::RefNull(wasm_encoder::HeapType::Abstract {
            shared: false,
            ty: wasm_encoder::AbstractHeapType::Array,
        }));
    }
    code.extend([
        W::I32Const(0),
        W::ArrayNewDefault(chars),
        W::Call(linker.import(Import::DocumentText)),
        W::LocalTee(result),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        W::RefNull(RefType::EQREF.heap_type),
        W::Else,
        W::LocalGet(result),
        cast(chars),
        W::StructNew(string),
        W::End,
    ]);
    Ok(())
}

// Accept the JDK provider names as aliases for the bundled fastxml implementations.
fn parser_provider<R: Read + Seek>(factory: Class, linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    let (jdk, implementation) = if factory == Factory {
        ("com.sun.org.apache.xerces.internal.jaxp.DocumentBuilderFactoryImpl", Factory)
    } else {
        ("com.sun.org.apache.xerces.internal.jaxp.SAXParserFactoryImpl", SaxFactoryImpl)
    };
    let error = Builtin::Document(ParserFactoryError);
    nonnull_with(0, error, linker, code);
    for name in [jdk, &implementation.name().replace('/', ".")] {
        code.extend([W::LocalGet(0), W::Call(super::concat::word(name, linker)),
            W::Call(linker.string_equals())]);
    }
    code.extend([W::I32Or, W::I32Eqz, W::If(BlockType::Empty)]);
    throw(error, linker, code);
    code.push(W::End);
}

fn parser_flag(class: u32, flag: i32, parameter: Option<u32>, code: &mut Vec<W<'static>>) {
    if let Some(value) = parameter {
        code.extend([W::LocalGet(0), cast(class)]);
        field(class, 0, 0, code);
        code.extend([
            W::I32Const(!flag),
            W::I32And,
            W::I32Const(flag),
            W::I32Const(0),
            W::LocalGet(value),
            W::Select,
            W::I32Or,
            W::StructSet {
                struct_type_index: class,
                field_index: 0,
            },
        ]);
    } else {
        field(class, 0, 0, code);
        code.extend([W::I32Const(flag), W::I32And, W::I32Eqz, W::I32Eqz]);
    }
}
