//! JAXP XML Schema factories and reusable validators over stream, SAX, StAX and DOM sources.
mod entity;
mod handler;
pub(super) mod reader;
mod resolver;
mod settings;
pub(super) mod stax;
use super::*;
use sax::RESOLVE_ENTITY2;
use streams::{reject, store};
const NONE: W<'static> = W::RefNull(HeapType::Abstract {
    shared: false,
    ty: wasm_encoder::AbstractHeapType::None,
});
// Validator.validate locals after the input stream scratch space.
const SOURCE_HANDLE: u32 = 8;
const DOM_INPUT: u32 = 9;
const IN_PLACE: u32 = 10;
const SAX_INPUT: u32 = 11;
const SAX: Builtin = Builtin::Document(SaxParsingError);
const ARGUMENT: Builtin = Builtin::IllegalArgumentException;
const XSD: &str = "http://www.w3.org/2001/XMLSchema";
const COMPILE: &str = "([Ljavax/xml/transform/Source;)Ljavax/xml/validation/Schema;";
const VALIDATE: &str = "(Ljavax/xml/transform/Source;Ljavax/xml/transform/Result;)V";

#[derive(Clone, Copy)]
pub(super) enum Op {
    Constructor,
    Abstract,
    NamedFactory,
    Event(i32),
    ReaderError,
    Locator,
    ResolveEntity,
    Factory(bool),
    Supported,
    Compile,
    Dynamic,
    Singleton,
    Location(bool),
    NewValidator,
    NewHandler,
    Forward(&'static str, &'static str, u32),
    SchemaElement(bool),
    Content(bool),
    Provider,
    TypeInfo(i32),
    Validate,
    Delegate,
    Handler(bool),
    Resolver(bool),
    Reset,
    Feature(bool),
    Property(bool),
}

impl Op {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (ValidatorHandlerImpl, "setDocumentLocator", "(Lorg/xml/sax/Locator;)V") => Self::Forward("setDocumentLocator", "(Lorg/xml/sax/Locator;)V", 1),
        (ValidatorHandlerImpl, "startDocument", "()V") => Self::Forward("startDocument", "()V", 0),
        (ValidatorHandlerImpl, "endDocument", "()V") => Self::Forward("endDocument", "()V", 0),
        (ValidatorHandlerImpl, "startPrefixMapping", "(Ljava/lang/String;Ljava/lang/String;)V") => Self::Forward("startPrefixMapping", "(Ljava/lang/String;Ljava/lang/String;)V", 2),
        (ValidatorHandlerImpl, "endPrefixMapping", "(Ljava/lang/String;)V") => Self::Forward("endPrefixMapping", "(Ljava/lang/String;)V", 1),
        (ValidatorHandlerImpl, "skippedEntity", "(Ljava/lang/String;)V") => Self::Forward("skippedEntity", "(Ljava/lang/String;)V", 1),
        (ValidatorHandlerImpl, "processingInstruction", "(Ljava/lang/String;Ljava/lang/String;)V") => Self::Forward("processingInstruction", "(Ljava/lang/String;Ljava/lang/String;)V", 2),
        (ValidatorHandlerImpl, "characters", "([CII)V") => Self::Forward("characters", "([CII)V", 3),
        (ValidatorHandlerImpl, "ignorableWhitespace", "([CII)V") => Self::Forward("ignorableWhitespace", "([CII)V", 3),
        (ValidatorHandlerImpl, "startElement", "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Lorg/xml/sax/Attributes;)V") => Self::SchemaElement(true),
        (ValidatorHandlerImpl, "endElement", "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V") => Self::SchemaElement(false),
        (SchemaEntityResolver, "resolveEntity", RESOLVE_ENTITY2) => Self::ResolveEntity,
        (SchemaEventSink, "setDocumentLocator", "(Lorg/xml/sax/Locator;)V") => Self::Locator,
        (SchemaEventSink, "error", "(Lorg/xml/sax/SAXParseException;)V") => Self::ReaderError,
        (SchemaEventSink, "startPrefixMapping", "(Ljava/lang/String;Ljava/lang/String;)V") => Self::Event(reader::MAPPING),
        (SchemaEventSink, "startElement", "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Lorg/xml/sax/Attributes;)V") => Self::Event(reader::START_ELEMENT),
        (SchemaEventSink, "endElement", "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V") => Self::Event(reader::END_ELEMENT),
        (SchemaEventSink, "characters" | "ignorableWhitespace", "([CII)V") => Self::Event(reader::CHARACTERS),
        (SchemaEventSink, "processingInstruction", "(Ljava/lang/String;Ljava/lang/String;)V") => Self::Event(reader::PROCESSING_INSTRUCTION),
        (SchemaFactoryLoader, "newFactory", "(Ljava/lang/String;)Ljavax/xml/validation/SchemaFactory;") => Self::Abstract,
        (TypeInfoProvider | TypeInfoProviderImpl, "getElementTypeInfo", "()Lorg/w3c/dom/TypeInfo;") => Self::TypeInfo(0),
        (TypeInfoProvider | TypeInfoProviderImpl, "getAttributeTypeInfo", "(I)Lorg/w3c/dom/TypeInfo;") => Self::TypeInfo(1),
        (TypeInfoProvider | TypeInfoProviderImpl, "isIdAttribute", "(I)Z") => Self::TypeInfo(2),
        (TypeInfoProvider | TypeInfoProviderImpl, "isSpecified", "(I)Z") => Self::TypeInfo(3),
        (ValidatorHandler | ValidatorHandlerImpl, "getTypeInfoProvider", "()Ljavax/xml/validation/TypeInfoProvider;") => Self::Provider,
        (ValidatorHandler | ValidatorHandlerImpl, "getContentHandler", "()Lorg/xml/sax/ContentHandler;") => Self::Content(false),
        (ValidatorHandler | ValidatorHandlerImpl, "setContentHandler", "(Lorg/xml/sax/ContentHandler;)V") => Self::Content(true),
        (Schema | SchemaImpl, "newValidatorHandler", "()Ljavax/xml/validation/ValidatorHandler;") => Self::NewHandler,
        (SchemaFactory, "newInstance", "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/ClassLoader;)Ljavax/xml/validation/SchemaFactory;") => Self::NamedFactory,
        (SchemaFactory | Schema | Validator | SchemaFactoryLoader | TypeInfoProvider | ValidatorHandler, "<init>", "()V") => Self::Constructor,
        (SchemaFactory, "newInstance", "(Ljava/lang/String;)Ljavax/xml/validation/SchemaFactory;") => Self::Factory(false),
        (SchemaFactory, "newDefaultInstance", "()Ljavax/xml/validation/SchemaFactory;") => Self::Factory(true),
        (SchemaFactory | SchemaFactoryImpl, "isSchemaLanguageSupported", "(Ljava/lang/String;)Z") => Self::Supported,
        (SchemaFactory, "newSchema", "(Ljava/io/File;)Ljavax/xml/validation/Schema;") => Self::Location(false),
        (SchemaFactory, "newSchema", "(Ljava/net/URL;)Ljavax/xml/validation/Schema;") => Self::Location(true),
        (SchemaFactory, "newSchema", "(Ljavax/xml/transform/Source;)Ljavax/xml/validation/Schema;") => Self::Singleton,
        (SchemaFactory | SchemaFactoryImpl, "newSchema", "()Ljavax/xml/validation/Schema;") => Self::Dynamic,
        (SchemaFactory | SchemaFactoryImpl, "newSchema", COMPILE) => Self::Compile,
        (Schema | SchemaImpl, "newValidator", "()Ljavax/xml/validation/Validator;") => Self::NewValidator,
        (Validator, "validate", "(Ljavax/xml/transform/Source;)V") => Self::Delegate,
        (Validator | ValidatorImpl, "validate", VALIDATE) => Self::Validate,
        (SchemaFactory | SchemaFactoryImpl | Validator | ValidatorImpl | ValidatorHandler | ValidatorHandlerImpl, "getFeature", "(Ljava/lang/String;)Z") => Self::Feature(false),
        (SchemaFactory | SchemaFactoryImpl | Validator | ValidatorImpl | ValidatorHandler | ValidatorHandlerImpl, "setFeature", "(Ljava/lang/String;Z)V") => Self::Feature(true),
        (SchemaFactory | SchemaFactoryImpl | Validator | ValidatorImpl | ValidatorHandler | ValidatorHandlerImpl, "getProperty", "(Ljava/lang/String;)Ljava/lang/Object;") => Self::Property(false),
        (SchemaFactory | SchemaFactoryImpl | Validator | ValidatorImpl | ValidatorHandler | ValidatorHandlerImpl, "setProperty", "(Ljava/lang/String;Ljava/lang/Object;)V") => Self::Property(true),
        (Validator | ValidatorImpl, "reset", "()V") => Self::Reset,
        (SchemaFactory | SchemaFactoryImpl | Validator | ValidatorImpl | ValidatorHandler | ValidatorHandlerImpl, "setResourceResolver", "(Lorg/w3c/dom/ls/LSResourceResolver;)V") => Self::Resolver(true),
        (SchemaFactory | SchemaFactoryImpl | Validator | ValidatorImpl | ValidatorHandler | ValidatorHandlerImpl, "getResourceResolver", "()Lorg/w3c/dom/ls/LSResourceResolver;") => Self::Resolver(false),
        (SchemaFactory | SchemaFactoryImpl | Validator | ValidatorImpl | ValidatorHandler | ValidatorHandlerImpl, "setErrorHandler", "(Lorg/xml/sax/ErrorHandler;)V") => Self::Handler(true),
        (SchemaFactory | SchemaFactoryImpl | Validator | ValidatorImpl | ValidatorHandler | ValidatorHandlerImpl, "getErrorHandler", "()Lorg/xml/sax/ErrorHandler;") => Self::Handler(false),
    }

    pub(super) fn flags(self, owner: Class) -> u16 {
        match self {
            Self::Constructor => crate::java::classfile::PROTECTED,
            Self::Factory(_) | Self::NamedFactory => PUBLIC | STATIC,
            Self::Singleton
            | Self::Delegate
            | Self::Location(_)
            | Self::Feature(_)
            | Self::Property(_) => PUBLIC,
            _ if owner.access() & ABSTRACT != 0 => PUBLIC | ABSTRACT,
            _ => PUBLIC,
        }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        owner: Class,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        if self.flags(owner) & ABSTRACT != 0 {
            code.push(W::Unreachable);
            return Ok(vec![]);
        }
        match self {
            Self::Constructor => {}
            Self::Abstract => unreachable!(),
            Self::NamedFactory => return settings::named_factory(class, linker, code),
            Self::ResolveEntity => return entity::resolve(class, linker, code),
            Self::Locator => {
                code.extend([W::LocalGet(0), cast(class), W::LocalGet(1), store(class, 1)])
            }
            Self::ReaderError => code.extend([W::LocalGet(1), W::Throw(exceptions::TAG)]),
            Self::Event(kind) => return reader::event(kind, class, linker, code),
            Self::Factory(default) => {
                if !default {
                    nonnull(0, linker, code);
                    code.extend([
                        W::LocalGet(0),
                        literal(XSD, linker),
                        W::Call(linker.string_equals()),
                        W::I32Eqz,
                    ]);
                    reject(ARGUMENT, linker, code);
                }
                let kind = if default {
                    jaxp::Factory::DefaultSchema
                } else {
                    jaxp::Factory::Schema
                };
                settings::factory(class, kind, linker, code)?;
                return Ok(vec![PAYLOAD, PAYLOAD]);
            }
            Self::Feature(set) | Self::Property(set) => {
                settings::emit(
                    class,
                    owner,
                    matches!(self, Self::Property(_)),
                    set,
                    linker,
                    code,
                );
            }
            Self::Supported => {
                nonnull(1, linker, code);
                code.extend([
                    W::LocalGet(1),
                    literal("", linker),
                    W::Call(linker.string_equals()),
                ]);
                reject(ARGUMENT, linker, code);
                code.extend([
                    W::LocalGet(1),
                    literal(XSD, linker),
                    W::Call(linker.string_equals()),
                ]);
            }
            Self::Location(url) => {
                nonnull(1, linker, code);
                let source = instance(StreamSource, linker);
                let ctor = linker
                    .construct(
                        class,
                        &MethodRef {
                            class: StreamSource.name().into(),
                            name: "<init>".into(),
                            descriptor: if url {
                                "(Ljava/lang/String;)V"
                            } else {
                                "(Ljava/io/File;)V"
                            }
                            .into(),
                        },
                        source,
                        source,
                    )?
                    .expect("StreamSource constructor");
                code.extend([W::StructNewDefault(source), W::LocalTee(2), W::LocalGet(1)]);
                if url {
                    code.push(W::Call(virtual_call(
                        Builtin::Url,
                        "toExternalForm",
                        "()Ljava/lang/String;",
                        linker,
                    )?));
                }
                code.extend([
                    W::Call(ctor),
                    W::LocalGet(0),
                    W::LocalGet(2),
                    W::Call(virtual_call(
                        Builtin::Document(SchemaFactory),
                        "newSchema",
                        "(Ljavax/xml/transform/Source;)Ljavax/xml/validation/Schema;",
                        linker,
                    )?),
                ]);
                return Ok(vec![PAYLOAD]);
            }
            Self::Singleton => {
                let array = linker.classes.load("[Ljavax/xml/transform/Source;")?;
                code.extend([
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::ArrayNewFixed {
                        array_type_index: array,
                        array_size: 1,
                    },
                    W::Call(virtual_call(
                        Builtin::Document(SchemaFactory),
                        "newSchema",
                        COMPILE,
                        linker,
                    )?),
                ]);
            }
            Self::Dynamic => {
                new_pool(None, linker, code);
                code.push(W::I32Const(1));
                settings::finish_schema(class, linker, code);
            }
            Self::Compile => {
                nonnull(1, linker, code);
                let array = linker.classes.load("[Ljavax/xml/transform/Source;")?;
                // Locals 2..5 are stream scratch. Preserve the enclosing array
                // and the system ID while consuming each individual source.
                code.extend([
                    W::LocalGet(1),
                    W::LocalTee(6),
                    cast(array),
                    W::ArrayLen,
                    W::LocalSet(7),
                    W::Block(BlockType::Empty),
                    W::Loop(BlockType::Empty),
                    W::LocalGet(9),
                    W::LocalGet(7),
                    W::I32GeU,
                    W::BrIf(1),
                    W::LocalGet(6),
                    cast(array),
                    W::LocalGet(9),
                    W::ArrayGet(array),
                    W::LocalSet(1),
                ]);
                nonnull(1, linker, code);
                code.extend([
                    W::LocalGet(1),
                    W::Call(virtual_call(
                        Builtin::Document(TransformSource),
                        "getSystemId",
                        "()Ljava/lang/String;",
                        linker,
                    )?),
                    W::LocalSet(11),
                ]);
                // SchemaFactory reports an unreadable source as a fatal SAX
                // diagnostic. Validator propagates the input IOException.
                code.push(W::Block(BlockType::Empty));
                exceptions::open_catch(code);
                schema_source(class, linker, code)?;
                code.extend([W::LocalSet(10), W::Br(2)]);
                exceptions::close_catch(code);
                code.push(W::LocalTee(2));
                let io = linker.classes.load_builtin(Builtin::IOException);
                linker.type_test(io, code);
                code.push(W::If(BlockType::Empty));
                report(class, 0, None, linker, code)?;
                code.extend([W::End, W::LocalGet(2), W::Throw(exceptions::TAG), W::End]);
                resolver::add(class, false, linker, code)?;
                code.extend([
                    W::LocalGet(9),
                    W::I32Const(1),
                    W::I32Add,
                    W::LocalSet(9),
                    W::Br(0),
                    W::End,
                    W::End,
                    W::LocalGet(8),
                    W::RefNull(RefType::EXTERNREF.heap_type),
                    NONE,
                    W::I32Const(2),
                    W::Call(linker.import(Import::XmlSchemaStage)),
                    W::Drop,
                    W::LocalTee(8),
                    W::RefIsNull,
                    W::If(BlockType::Empty),
                ]);
                report(class, 0, None, linker, code)?;
                code.extend([W::End, W::LocalGet(8)]);
                field(class, settings::ALLOW_HINTS, 0, code);
                settings::finish_schema(class, linker, code);
                return Ok(stax::locals(
                    2,
                    vec![
                        PAYLOAD,
                        PAYLOAD,
                        EXTERN,
                        ValType::I32,
                        PAYLOAD,
                        ValType::I32,
                        EXTERN,
                        ValType::I32,
                        EXTERN,
                    ],
                ));
            }
            Self::Forward(name, descriptor, count) => {
                return handler::forward(class, name, descriptor, count, linker, code);
            }
            Self::SchemaElement(start) => return handler::element(class, start, linker, code),
            Self::TypeInfo(op) => handler::query(class, op, linker, code),
            Self::Provider => field(class, 8, 0, code),
            Self::Content(false) => field(class, 7, 0, code),
            Self::Content(true) => {
                code.extend([W::LocalGet(0), cast(class), W::LocalGet(1), store(class, 7)])
            }
            Self::NewValidator | Self::NewHandler => {
                code.push(NONE);
                field(class, 1, 0, code);
                code.push(W::If(BlockType::Result(EXTERN)));
                new_pool(Some((class, 0)), linker, code);
                code.push(W::Else);
                field(class, 0, 0, code);
                code.push(W::End);
                code.push(NONE);
                field(class, 1, 0, code);
                if matches!(self, Self::NewHandler) {
                    field(class, 2, 0, code);
                    code.push(NONE);
                    field(class, 4, 0, code);
                    code.extend([
                        NONE,
                        W::StructNewDefault(instance(TypeInfoProviderImpl, linker)),
                        W::I32Const(0),
                        NONE,
                        NONE,
                        W::RefNull(RefType::EXTERNREF.heap_type),
                        W::StructNew(instance(ValidatorHandlerImpl, linker)),
                    ]);
                } else {
                    settings::initial(class, code);
                    code.push(W::StructNew(instance(ValidatorImpl, linker)));
                }
            }
            Self::Delegate => {
                code.extend([
                    W::LocalGet(0),
                    W::LocalGet(1),
                    NONE,
                    W::Call(virtual_call(
                        Builtin::Document(Validator),
                        "validate",
                        VALIDATE,
                        linker,
                    )?),
                ]);
            }
            Self::Validate => {
                nonnull(1, linker, code);
                let stax_source = instance(StaxSource, linker);
                let stax_result = instance(StaxResult, linker);
                code.extend([
                    W::LocalGet(1),
                    W::RefTestNonNull(HeapType::Concrete(stax_source)),
                    W::LocalTee(stax::ACTIVE),
                    W::If(BlockType::Empty),
                    W::LocalGet(2),
                    W::RefTestNullable(HeapType::Concrete(stax_result)),
                    W::I32Eqz,
                ]);
                reject(ARGUMENT, linker, code);
                stax::read(stax_source, linker, code)?;
                code.push(W::LocalSet(SOURCE_HANDLE));
                field(stax_source, 2, 1, code);
                code.extend([W::LocalSet(4), W::Else]);
                let dom_source = instance(DomSource, linker);
                let dom_result = instance(DomResult, linker);
                code.extend([
                    W::LocalGet(1),
                    W::RefTestNonNull(HeapType::Concrete(dom_source)),
                    W::LocalTee(DOM_INPUT),
                    W::If(BlockType::Empty),
                    W::LocalGet(2),
                    W::RefTestNullable(HeapType::Concrete(dom_result)),
                    W::I32Eqz,
                ]);
                reject(ARGUMENT, linker, code);
                field(dom_source, 0, 1, code);
                code.extend([
                    W::LocalTee(3),
                    W::RefIsNull,
                    W::If(BlockType::Empty),
                    W::Return,
                    W::End,
                ]);
                let node = linker.classes.load_builtin(Builtin::Document(NodeImpl));
                code.extend([
                    W::LocalGet(3),
                    W::RefTestNonNull(HeapType::Concrete(node)),
                    W::I32Eqz,
                ]);
                reject(ARGUMENT, linker, code);
                // A null Result is validation-only. Only an explicitly identical
                // source and destination node requests in-place augmentation.
                code.extend([
                    W::LocalGet(2),
                    W::RefIsNull,
                    W::If(BlockType::Result(ValType::I32)),
                    W::I32Const(0),
                    W::Else,
                ]);
                field(dom_result, 0, 2, code);
                code.extend([
                    W::LocalGet(3),
                    W::RefEq,
                    W::End,
                    W::LocalTee(IN_PLACE),
                    W::If(BlockType::Empty),
                ]);
                streams::handle(node, 3, code);
                code.extend([W::LocalSet(SOURCE_HANDLE), W::Else]);
                streams::handle(node, 3, code);
                code.extend([
                    W::RefNull(RefType::EXTERNREF.heap_type),
                    W::RefNull(RefType::EXTERNREF.heap_type),
                    W::Call(linker.import(Import::XmlCopy)),
                    W::LocalSet(SOURCE_HANDLE),
                ]);
                reject(SAX, linker, code);
                code.extend([W::End, NONE, W::LocalSet(3)]);
                field(dom_source, 1, 1, code);
                code.extend([W::LocalSet(4), W::Else]);
                let sax = instance(SaxSource, linker);
                let sax_result = instance(SaxResult, linker);
                code.extend([
                    W::LocalGet(1),
                    W::RefTestNonNull(HeapType::Concrete(sax)),
                    W::LocalTee(SAX_INPUT),
                    W::If(BlockType::Empty),
                    W::LocalGet(2),
                    W::RefTestNullable(HeapType::Concrete(sax_result)),
                    W::I32Eqz,
                ]);
                reject(ARGUMENT, linker, code);
                sax_input(class, sax, true, linker, code)?;
                code.push(W::LocalSet(SOURCE_HANDLE));
                let input = instance(InputSource, linker);
                field(input, transform::PUBLIC_ID, 1, code);
                code.push(W::LocalSet(3));
                field(input, transform::SYSTEM_ID, 1, code);
                code.extend([W::LocalSet(4), W::Else]);
                let result = instance(StreamResult, linker);
                code.extend([
                    W::LocalGet(2),
                    W::RefTestNullable(HeapType::Concrete(result)),
                    W::I32Eqz,
                ]);
                reject(ARGUMENT, linker, code);
                transform::system::check_http_result(true, 3, linker, code)?;
                read(3, linker, code)?;
                // Keep the raw validation path for validate(source). Output
                // needs a mutable tree for schema defaults and serialization.
                code.extend([
                    W::LocalSet(SOURCE_HANDLE),
                    W::LocalGet(2),
                    W::RefIsNull,
                    W::I32Eqz,
                ]);
                field(class, 3, 0, code);
                code.extend([
                    W::I32Or,
                    W::If(BlockType::Empty),
                    W::LocalGet(SOURCE_HANDLE),
                    W::RefAsNonNull,
                    W::I32Const(
                        doc::PARSE_NAMESPACES
                            | doc::PARSE_COALESCE
                            | doc::PARSE_SKIP_COMMENTS
                            | doc::PARSE_SCHEMA_LOCATIONS,
                    ),
                    NONE,
                    NONE,
                    W::Call(linker.import(Import::XmlParseInput)),
                    W::LocalSet(SOURCE_HANDLE),
                    W::I32Eqz,
                ]);
                reject(SAX, linker, code);
                code.push(W::End);
                let source = instance(StreamSource, linker);
                field(source, transform::PUBLIC_ID, 1, code);
                code.push(W::LocalSet(3));
                field(source, transform::SYSTEM_ID, 1, code);
                code.push(W::LocalSet(4));
                code.extend([
                    W::End,
                    W::End,
                    W::End,
                    W::LocalGet(SOURCE_HANDLE),
                    W::RefAsNonNull,
                ]);
                field(class, 3, 0, code);
                code.push(W::If(BlockType::Result(EXTERN)));
                resolver::add(class, true, linker, code)?;
                code.push(W::Else);
                field(class, 1, 0, code);
                code.extend([W::End, W::RefAsNonNull]);
                check(class, false, 5, 6, 7, (3, 4), linker, code)?;
                code.extend([
                    W::LocalGet(2),
                    W::RefIsNull,
                    W::LocalGet(IN_PLACE),
                    W::I32Or,
                    W::If(BlockType::Empty),
                    W::Return,
                    W::End,
                    W::LocalGet(stax::ACTIVE),
                    W::If(BlockType::Empty),
                ]);
                transform::stax_output(class, SOURCE_HANDLE, 4, 12, linker, code)?;
                code.extend([
                    W::Return,
                    W::End,
                    W::LocalGet(DOM_INPUT),
                    W::If(BlockType::Empty),
                ]);
                transform::dom_output(true, SOURCE_HANDLE, 3, 4, 5, linker, code)?;
                code.extend([W::Else, W::LocalGet(SAX_INPUT), W::If(BlockType::Empty)]);
                transform::sax_output(class, None, SOURCE_HANDLE, 3, 4, 12, linker, code)?;
                code.push(W::Else);
                transform::stream_output(None, SOURCE_HANDLE, 3, 6, 4, linker, code)?;
                code.extend([W::End, W::End]);
                return Ok(stax::locals(
                    3,
                    vec![
                        PAYLOAD,
                        PAYLOAD,
                        EXTERN,
                        ValType::I32,
                        ValType::I32,
                        EXTERN,
                        ValType::I32,
                        ValType::I32,
                        ValType::I32,
                        PAYLOAD,
                    ],
                ));
            }
            Self::Resolver(set) => {
                let index = if owner == SchemaFactoryImpl { 1 } else { 2 };
                if set {
                    code.extend([
                        W::LocalGet(0),
                        cast(class),
                        W::LocalGet(1),
                        store(class, index),
                    ]);
                } else {
                    field(class, index, 0, code);
                }
            }
            Self::Handler(false) => field(class, 0, 0, code),
            Self::Handler(true) | Self::Reset => {
                if matches!(self, Self::Reset) {
                    code.extend([W::LocalGet(0), cast(class), NONE, store(class, 2)]);
                    settings::reset(class, instance(SchemaImpl, linker), code);
                    field(class, 3, 0, code);
                    code.extend([W::If(BlockType::Empty), W::LocalGet(0), cast(class)]);
                    new_pool(Some((class, 1)), linker, code);
                    code.extend([store(class, 1), W::End]);
                }
                code.extend([
                    W::LocalGet(0),
                    cast(class),
                    if matches!(self, Self::Reset) {
                        NONE
                    } else {
                        W::LocalGet(1)
                    },
                    store(class, 0),
                ]);
            }
        }
        Ok(vec![])
    }
}

fn new_pool<R: Read + Seek>(
    seed: Option<(u32, u32)>,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    if let Some((class, index)) = seed {
        field(class, index, 0, code);
    } else {
        code.push(W::RefNull(RefType::EXTERNREF.heap_type));
    }
    code.extend([
        W::RefNull(RefType::EXTERNREF.heap_type),
        NONE,
        W::I32Const(if seed.is_some() { 6 } else { 4 }),
        W::Call(linker.import(Import::XmlSchemaStage)),
        W::Drop,
    ]);
}

fn resolve_resource<R: Read + Seek>(l: &mut Linker<R>) -> Result<W<'static>> {
    const RESOLVE: &str = concat!(
        "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;",
        "Ljava/lang/String;Ljava/lang/String;)Lorg/w3c/dom/ls/LSInput;"
    );
    Ok(W::Call(virtual_call(
        Builtin::Document(LSResourceResolver),
        "resolveResource",
        RESOLVE,
        l,
    )?))
}

fn literal<R: Read + Seek>(text: &str, linker: &mut Linker<R>) -> W<'static> {
    W::Call(
        linker
            .string_literal(&text.encode_utf16().collect::<Vec<_>>())
            .1,
    )
}

// The schema array is retained in local 6. Each iteration may consume
// local 1 and the four read_stream scratch slots, including for SAX input.
fn schema_source<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    nonnull(1, linker, code);
    let stax = instance(StaxSource, linker);
    code.extend([
        W::LocalGet(1),
        W::RefTestNonNull(HeapType::Concrete(stax)),
        W::If(BlockType::Result(EXTERN)),
    ]);
    stax::read(stax, linker, code)?;
    code.push(W::Else);
    let dom = instance(DomSource, linker);
    let sax = instance(SaxSource, linker);
    let node = linker.classes.load_builtin(Builtin::Document(NodeImpl));
    code.extend([
        W::LocalGet(1),
        W::RefTestNonNull(HeapType::Concrete(dom)),
        W::If(BlockType::Result(EXTERN)),
    ]);
    field(dom, 0, 1, code);
    code.extend([
        W::LocalTee(2),
        W::RefTestNonNull(HeapType::Concrete(node)),
        W::I32Eqz,
    ]);
    reject(SAX, linker, code);
    streams::handle(node, 2, code);
    code.extend([
        W::Else,
        W::LocalGet(1),
        W::RefTestNonNull(HeapType::Concrete(sax)),
        W::If(BlockType::Result(EXTERN)),
    ]);
    sax_input(class, sax, false, linker, code)?;
    code.push(W::Else);
    read(2, linker, code)?;
    code.extend([W::End, W::End, W::End, W::RefAsNonNull]);
    Ok(())
}

fn sax_input<R: Read + Seek>(
    class: u32,
    sax: u32,
    validating: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let start = if validating { 3 } else { 2 };
    let input = instance(InputSource, linker);
    field(sax, 0, 1, code);
    code.push(W::LocalSet(reader::READER));
    field(sax, 1, 1, code);
    code.push(W::LocalSet(1));
    nonnull(1, linker, code);
    code.extend([
        W::LocalGet(reader::READER),
        W::RefIsNull,
        W::If(BlockType::Result(EXTERN)),
    ]);
    transform::read_source(1, input, start, start + 1, true, SAX, linker, code)?;
    code.extend([
        W::RefAsNonNull,
        W::I32Const(
            doc::PARSE_NAMESPACES
                | doc::PARSE_COALESCE
                | doc::PARSE_SKIP_COMMENTS
                | doc::PARSE_SCHEMA_LOCATIONS,
        ),
    ]);
    for index in [transform::ENCODING, transform::SYSTEM_ID] {
        field(input, index, 1, code);
        code.push(W::LocalSet(start));
        transform::chars(start, true, linker, code)?;
    }
    code.extend([
        W::Call(linker.import(Import::XmlParseInput)),
        W::LocalSet(start + 2),
        W::I32Eqz,
    ]);
    reject(SAX, linker, code);
    code.extend([W::LocalGet(start + 2), W::RefAsNonNull, W::Else]);
    reader::parse(class, validating, linker, code)?;
    code.push(W::End);
    Ok(())
}

fn read<R: Read + Seek>(
    start: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    nonnull(1, linker, code);
    let stream = instance(StreamSource, linker);
    code.extend([
        W::LocalGet(1),
        W::RefTestNonNull(HeapType::Concrete(stream)),
        W::I32Eqz,
    ]);
    reject(ARGUMENT, linker, code);
    transform::read_source(1, stream, start, start + 1, true, SAX, linker, code)?;
    code.push(W::RefAsNonNull);
    Ok(())
}

// Both callers have finished consuming their input. Reuse the stream
// scratch locals for the report handle and the number of diagnostics.
pub(super) fn check<R: Read + Seek>(
    class: u32,
    builder: bool,
    handle: u32,
    count: u32,
    index: u32,
    ids: (u32, u32),
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let handler = if builder { 3 } else { 0 };
    if builder {
        code.push(W::I32Const(1));
    } else {
        // DOM inputs and stream outputs both require schema augmentation.
        code.extend([
            W::LocalGet(2),
            W::RefIsNull,
            W::I32Eqz,
            W::LocalGet(DOM_INPUT),
            W::I32Or,
            W::LocalGet(SAX_INPUT),
            W::I32Or,
            W::LocalGet(stax::ACTIVE),
            W::I32Or,
        ]);
        field(class, 3, 0, code);
        code.push(W::I32Or);
    }
    code.extend([
        W::Call(linker.import(Import::XmlSchemaCheck)),
        W::LocalSet(count),
        W::LocalSet(handle),
        W::LocalGet(count),
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Empty),
    ]);
    report(class, handler, None, linker, code)?;
    code.extend([
        W::End,
        W::I32Const(0),
        W::LocalSet(index),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(index),
        W::LocalGet(count),
        W::I32GeS,
        W::BrIf(1),
    ]);
    if !builder {
        // StAX validation surfaces the transformer failure as a SAXException.
        field(class, handler, 0, code);
        code.extend([W::RefIsNull, W::LocalGet(stax::ACTIVE), W::I32And]);
        reject(Builtin::Document(SaxError), linker, code);
    }
    if builder {
        field(class, handler, 0, code);
        code.extend([W::RefIsNull, W::BrIf(1)]);
    }
    report(class, handler, Some((handle, index, ids)), linker, code)?;
    code.extend([
        W::LocalGet(index),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(index),
        W::Br(0),
        W::End,
        W::End,
    ]);
    Ok(())
}

fn report<R: Read + Seek>(
    class: u32,
    handler: u32,
    diagnostic: Option<(u32, u32, (u32, u32))>,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let temp = if handler == 0 {
        17
    } else {
        diagnostic.map_or(0, |(_, index, _)| index - 1)
    };
    report_at(class, handler, diagnostic, (1, temp), true, linker, code)
}

fn report_at<R: Read + Seek>(
    class: u32,
    handler: u32,
    diagnostic: Option<(u32, u32, (u32, u32))>,
    (error, temp): (u32, u32),
    source: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let fatal = diagnostic.is_none();
    let method = if fatal { "fatalError" } else { "error" };
    let exception = linker.exception(SAX);
    // Source has already been consumed. Keep one exception for callbacks and rethrow.
    code.extend([
        W::StructNewDefault(exception),
        W::LocalTee(error),
        cast(exception),
    ]);
    if let Some((handle, index, _)) = diagnostic {
        code.extend([
            W::LocalGet(handle),
            W::RefAsNonNull,
            W::LocalGet(index),
            W::I32Const(0),
            W::ArrayNewDefault(linker.classes.load("[C")?),
            W::Call(linker.import(Import::XmlSchemaDiagnostic)),
            W::StructNew(linker.runtime_string()),
        ]);
    } else {
        code.push(literal("Cannot parse XML or schema", linker));
    }
    code.push(store(exception, exceptions::DETAIL_FIELD));
    if let Some((handle, index, (public, system))) = diagnostic {
        let location = super::sax::ERROR_LOCATION;
        for (offset, local) in [(0, public), (1, system)] {
            code.extend([W::LocalGet(error), cast(exception)]);
            // An entity owns its identifiers even when both are null.
            // Builder's resolver error scratch is dead after parsing.

            code.extend([
                W::LocalGet(handle),
                W::RefAsNonNull,
                W::LocalGet(index),
                W::I32Const(2),
                W::Call(linker.import(Import::XmlSchemaLocation)),
            ]);
            if source && handler == 0 {
                // Explicit readers without a Locator also suppress fallback.
                code.extend([
                    W::LocalGet(SAX_INPUT),
                    W::LocalGet(reader::READER),
                    W::RefIsNull,
                    W::I32Eqz,
                    W::I32And,
                    W::I32Or,
                ]);
            }
            code.extend([
                W::If(BlockType::Result(PAYLOAD)),
                W::LocalGet(handle),
                W::RefAsNonNull,
                W::LocalGet(index),
                W::I32Const(offset as i32),
                W::I32Const(0),
                W::ArrayNewDefault(linker.classes.load("[C")?),
                W::Call(linker.import(Import::XmlSchemaDiagnosticId)),
                W::LocalTee(temp),
                W::RefIsNull,
                W::If(BlockType::Result(PAYLOAD)),
                NONE,
                W::Else,
                W::LocalGet(temp),
                W::StructNew(linker.runtime_string()),
                W::End,
                W::Else,
                W::LocalGet(local),
                W::End,
            ]);
            code.push(store(exception, location + offset));
        }
        for column in 0..=1 {
            code.extend([
                W::LocalGet(error),
                cast(exception),
                W::LocalGet(handle),
                W::RefAsNonNull,
                W::LocalGet(index),
                W::I32Const(column),
                W::Call(linker.import(Import::XmlSchemaLocation)),
                W::I32Const(1),
                W::I32Add,
                store(exception, location + 2 + column as u32),
            ]);
        }
    }
    // Slot 2 must retain the Result across recoverable diagnostics.
    field(class, handler, 0, code);
    code.extend([
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(error),
        W::Throw(exceptions::TAG),
        W::End,
    ]);
    field(class, handler, 0, code);
    code.extend([
        W::LocalGet(error),
        W::Call(virtual_call(
            Builtin::Document(SaxErrorHandler),
            method,
            "(Lorg/xml/sax/SAXParseException;)V",
            linker,
        )?),
    ]);
    if fatal {
        code.extend([W::LocalGet(error), W::Throw(exceptions::TAG)]);
    }
    Ok(())
}
