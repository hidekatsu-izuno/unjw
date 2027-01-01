//! Callbacks from the XML parser into the owning Java store.

use super::*;
use crate::wasm::bytecode::{arrays::ARRAY_HEAP, exceptions::TAG};

const READER_SLOT: u32 = abi::READER_SLOT as u32;
const LOCATOR_SLOT: u32 = 1;
const STREAM_SLOT: u32 = 2;
const CHUNK: i32 = 4096;

pub(super) fn parse<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const SOURCE: u32 = 1;
    const STREAM: u32 = 2;
    const CHAR_MODE: u32 = 3;
    const CONTEXT: u32 = 4;
    const LABEL: u32 = 5;
    const FAILURE: u32 = 6;
    const CLOSE_FAILURE: u32 = 7;

    nonnull_with(SOURCE, Builtin::IllegalArgumentException, linker, code);
    field(class, PARSING, 0, code);
    code.push(W::If(BlockType::Empty));
    let sax_error = linker.exception(Builtin::Document(SaxError));
    parse_error::throw_message(
        sax_error,
        W::Call(crate::wasm::bytecode::concat::word(
            "The XML reader is already parsing",
            linker,
        )),
        code,
    );
    code.push(W::End);
    code.extend([
        W::LocalGet(SOURCE),
        W::Call(call(
            InputSource,
            "getCharacterStream",
            "()Ljava/io/Reader;",
            linker,
        )?),
        W::LocalTee(STREAM),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(SOURCE),
        W::Call(call(
            InputSource,
            "getByteStream",
            "()Ljava/io/InputStream;",
            linker,
        )?),
        W::LocalTee(STREAM),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    code.extend([
        W::LocalGet(SOURCE),
        W::Call(call(InputSource, "getSystemId", STRING, linker)?),
        W::LocalTee(LABEL),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    parse_error::throw_message(
        sax_error,
        W::Call(crate::wasm::bytecode::concat::word(
            "The SAX input has no byte or character stream",
            linker,
        )),
        code,
    );
    code.push(W::End);
    super::super::transform::system::open_input(class, LABEL, STREAM, linker, code)?;
    code.extend([
        W::End,
        W::Else,
        W::I32Const(abi::CHARACTERS),
        W::LocalSet(CHAR_MODE),
        W::End,
    ]);

    let context = instance(SaxContext, linker);
    code.push(W::LocalGet(0));
    for name in ["getPublicId", "getSystemId"] {
        code.extend([
            W::LocalGet(SOURCE),
            W::Call(call(InputSource, name, STRING, linker)?),
        ]);
    }
    code.extend([
        W::I32Const(1),
        W::I32Const(1),
        W::Call(concat::word("1.0", linker)),
        W::LocalGet(CHAR_MODE),
        W::If(BlockType::Result(PAYLOAD)),
        NO_REF,
        W::Else,
        W::Call(concat::word("UTF-8", linker)),
        W::End,
        W::StructNew(instance(SaxLocatorImpl, linker)),
        W::LocalGet(STREAM),
        W::I32Const(0),
        NO_REF,
        W::StructNew(context),
        W::LocalSet(CONTEXT),
        W::LocalGet(SOURCE),
        W::Call(call(InputSource, "getEncoding", STRING, linker)?),
        W::LocalSet(LABEL),
    ]);
    write(class, 0, PARSING, W::I32Const(1), code);

    let bytes = linker.classes.load("[B")?;
    let chars = linker.classes.load("[C")?;
    let strings = linker.runtime_string();
    let objects = linker.classes.load("[Ljava/lang/Object;")?;
    let mut static_method = |name: &str, descriptor: &str| {
        linker.call(
            context,
            &MethodRef {
                class: SaxContext.name().into(),
                name: name.into(),
                descriptor: descriptor.into(),
            },
            false,
        )
    };
    let read = static_method("read", GUEST_READ)?;
    let event = static_method("event", GUEST_EVENT)?;
    let resolve = static_method("resolve", GUEST_RESOLVE)?;
    // Preserve the original streaming import and avoid allocating an entity
    // context when the reader has no application resolver.
    field(class, RESOLVER, 0, code);
    code.extend([W::RefIsNull, W::If(BlockType::Empty)]);
    for resolved in [false, true] {
        if resolved {
            code.push(W::Else);
        }
        code.extend([
            W::LocalGet(CONTEXT),
            cast(context),
            W::RefFunc(read),
            W::RefFunc(event),
            W::LocalGet(CHAR_MODE),
            W::If(BlockType::Result(PAYLOAD)),
            W::I32Const(CHUNK),
            W::ArrayNewDefault(chars),
            W::Else,
            W::I32Const(CHUNK),
            W::ArrayNewDefault(bytes),
            W::End,
            W::RefCastNonNull(ARRAY_HEAP),
            W::ArrayNewFixed {
                array_type_index: chars,
                array_size: 0,
            },
            W::StructNewDefault(strings),
            W::ArrayNewFixed {
                array_type_index: objects,
                array_size: 0,
            },
            W::LocalGet(LABEL),
            W::RefIsNull,
            W::If(BlockType::Result(ValType::Ref(RefType {
                nullable: true,
                heap_type: ARRAY_HEAP,
            }))),
            W::RefNull(ARRAY_HEAP),
            W::Else,
        ]);
        code.extend(standard::text(LABEL, strings, chars));
        code.push(W::End);
        field(class, OPTIONS, 0, code);
        if linker.classes.target_release() == 8 {
            code.extend([
                W::I32Const(abi::LEGACY_BYTE_ERRORS | abi::LEGACY_DTD_ERRORS),
                W::I32Or,
            ]);
        }
        field(class, LEXICAL, 0, code);
        code.extend([
            W::RefIsNull,
            W::I32Eqz,
            W::I32Const(abi::LEXICAL_EVENTS),
            W::I32Mul,
            W::I32Or,
            W::LocalGet(CHAR_MODE),
            W::I32Or,
        ]);
        if resolved {
            field(class, RESOLVER, 0, code);
            code.extend([
                W::StructNewDefault(context),
                W::RefFunc(resolve),
                W::I32Const(0),
                W::ArrayNewDefault(bytes),
            ]);
            field(context, LOCATOR_SLOT, CONTEXT, code);
            code.extend([
                cast(instance(SaxLocatorImpl, linker)),
                get(instance(SaxLocatorImpl, linker), 1),
                W::LocalSet(LABEL),
            ]);
            super::super::transform::chars(LABEL, true, linker, code)?;
            code.push(W::Call(linker.import(Import::SaxParseResolved)));
        } else {
            code.push(W::Call(linker.import(Import::SaxParse)));
        }
        code.push(W::LocalSet(FAILURE));
    }
    code.push(W::End);
    write(class, 0, PARSING, W::I32Const(0), code);

    // SAX owns its input. Keep the parse failure when closing the stream also fails.
    exceptions::open_catch(code);
    code.extend([
        W::LocalGet(CHAR_MODE),
        W::If(BlockType::Empty),
        W::LocalGet(STREAM),
        W::Call(call(CharacterReader, "close", "()V", linker)?),
        W::Else,
        W::LocalGet(STREAM),
        W::Call(virtual_call(Builtin::InputStream, "close", "()V", linker)?),
        W::End,
        W::LocalGet(FAILURE),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::Return,
        W::End,
        W::LocalGet(FAILURE),
        W::Throw(TAG),
    ]);
    exceptions::close_catch(code);
    code.extend([
        W::LocalSet(CLOSE_FAILURE),
        W::LocalGet(FAILURE),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        W::LocalGet(CLOSE_FAILURE),
        W::Else,
        W::LocalGet(FAILURE),
        W::End,
        W::Throw(TAG),
    ]);
    Ok(vec![
        PAYLOAD,
        ValType::I32,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
    ])
}

pub(super) fn read<R: Read + Seek>(
    context: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    read_stream_callback(context, STREAM_SLOT, linker, code)
}

pub(in crate::wasm::bytecode::documents) fn read_stream_callback<R: Read + Seek>(
    context: u32,
    stream_slot: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let chars = linker.classes.load("[C")?;
    let read_chars = call(CharacterReader, "read", "([CII)I", linker)?;
    let read_bytes = virtual_call(Builtin::InputStream, "read", "([BII)I", linker)?;
    exceptions::open_catch(code);
    code.extend([
        W::LocalGet(0),
        cast(context),
        W::LocalGet(1),
        W::RefTestNonNull(HeapType::Concrete(chars)),
        W::If(BlockType::Result(ValType::I32)),
    ]);
    for (index, read) in [read_chars, read_bytes].into_iter().enumerate() {
        if index == 1 {
            code.push(W::Else);
        }
        field(context, stream_slot, 0, code);
        code.extend([
            W::LocalGet(1),
            W::I32Const(0),
            W::LocalGet(2),
            W::Call(read),
        ]);
    }
    code.extend([
        W::End,
        W::StructSet {
            struct_type_index: context,
            field_index: abi::READ_COUNT as u32,
        },
        NO_REF,
        W::Return,
    ]);
    exceptions::close_catch(code);
    Ok(Vec::new())
}

pub(super) fn event<R: Read + Seek>(
    context: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const KIND: u32 = 1;
    const ITEMS: u32 = 2;
    const LOCATOR: u32 = 5;
    const HANDLER: u32 = 6;
    const ERROR_VALUE: u32 = 7;
    const CHARS: u32 = 8;
    let locator = instance(SaxLocatorImpl, linker);
    let reader = instance(SaxReaderImpl, linker);
    let list = linker.classes.load("[Ljava/lang/Object;")?;
    let text = linker.runtime_string();
    let chars = linker.classes.load("[C")?;
    let item = |index| {
        [
            W::LocalGet(ITEMS),
            cast(list),
            W::I32Const(index),
            W::ArrayGet(list),
        ]
    };
    let case = |event| {
        [
            W::LocalGet(KIND),
            W::I32Const(event),
            W::I32Eq,
            W::If(BlockType::Empty),
        ]
    };

    exceptions::open_catch(code);
    field(context, LOCATOR_SLOT, 0, code);
    code.push(W::LocalSet(LOCATOR));
    code.extend(case(abi::XML_DECLARATION));
    // Xerces changes Locator2's XML version after the declaration callback.
    if linker.classes.target_release() >= 14 {
        field(context, READER_SLOT, 0, code);
        code.extend([
            cast(reader),
            get(reader, CONTENT),
            W::LocalTee(HANDLER),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::LocalGet(HANDLER),
        ]);
        for argument in 0..3 {
            code.extend(item(argument));
        }
        code.extend([
            W::Call(call(SaxContentHandler, "declaration", ELEMENT, linker)?),
            W::End,
        ]);
    }
    code.extend(item(0));
    code.extend([
        W::LocalTee(CHARS),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    write(locator, LOCATOR, 4, W::LocalGet(CHARS), code);
    code.extend([W::End, NO_REF, W::Return, W::End]);
    code.extend(case(abi::LOCATOR_ENCODING));
    code.extend([W::LocalGet(LOCATOR), cast(locator)]);
    code.extend(item(0));
    code.extend([
        W::StructSet {
            struct_type_index: locator,
            field_index: 5,
        },
        W::End,
    ]);
    for (slot, argument) in [(2, 3), (3, 4)] {
        code.extend([
            W::LocalGet(argument),
            W::I32Const(0),
            W::I32GtS,
            W::If(BlockType::Empty),
        ]);
        write(locator, LOCATOR, slot, W::LocalGet(argument), code);
        code.push(W::End);
    }

    for (kind, class) in [
        (abi::UNSUPPORTED_ENCODING, UnsupportedEncoding),
        (abi::MALFORMED_BYTES, MalformedByteSequence),
    ] {
        if kind == abi::MALFORMED_BYTES && linker.classes.target_release() != 8 {
            continue;
        }
        code.extend(case(kind));
        code.extend(item(0));
        code.push(W::LocalSet(ERROR_VALUE));
        exceptions::throw_new_with_message(
            linker.exception(Builtin::Document(class)),
            W::LocalGet(ERROR_VALUE),
            code,
        );
        code.push(W::End);
    }

    let exception = linker.exception(Builtin::Document(SaxParsingError));
    for (kind, method) in [(abi::FATAL, "fatalError"), (abi::VALIDITY_ERROR, "error")] {
        code.extend(case(kind));
        code.extend(item(0));
        code.push(W::LocalSet(ERROR_VALUE));
        let throwable = exceptions::new_throwable(
            exception,
            NO_REF,
            W::LocalGet(ERROR_VALUE),
            linker.classes.target_release() > 8,
        );
        code.extend(throwable[..5].iter().cloned());
        code.push(NO_REF);
        for slot in 0..4 {
            field(locator, slot, LOCATOR, code);
            if slot >= 2 {
                code.extend([W::I32Const(1), W::I32Add]);
            }
        }
        code.extend([W::StructNew(exception), W::LocalSet(ERROR_VALUE)]);
        field(context, READER_SLOT, 0, code);
        code.extend([
            cast(reader),
            get(reader, ERRORS),
            W::LocalTee(HANDLER),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::LocalGet(HANDLER),
            W::LocalGet(ERROR_VALUE),
            W::Call(call(SaxErrorHandler, method, ERROR, linker)?),
            W::End,
        ]);
        if kind == abi::FATAL {
            code.extend([W::LocalGet(ERROR_VALUE), W::Throw(TAG)]);
        } else {
            code.extend([NO_REF, W::Return]);
        }
        code.push(W::End);
    }

    // DTD and declaration listeners are independent of the content handler.
    for (kind, slot, owner, name, descriptor, count) in [
        (abi::ELEMENT_DECL, DECLARATIONS, SaxDeclHandler, "elementDecl", TWO_STRINGS, 2),
        (abi::ATTRIBUTE_DECL, DECLARATIONS, SaxDeclHandler, "attributeDecl",
            "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V", 5),
        (abi::INTERNAL_ENTITY_DECL, DECLARATIONS, SaxDeclHandler, "internalEntityDecl", TWO_STRINGS, 2),
        (abi::EXTERNAL_ENTITY_DECL, DECLARATIONS, SaxDeclHandler, "externalEntityDecl", ELEMENT, 3),
        (abi::NOTATION_DECL, DTD, SaxDtdHandler, "notationDecl", ELEMENT, 3),
        (abi::UNPARSED_ENTITY_DECL, DTD, SaxDtdHandler, "unparsedEntityDecl",
            "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V", 4),
    ] {
        code.extend(case(kind));
        field(context, READER_SLOT, 0, code);
        code.extend([
            cast(reader), get(reader, slot), W::LocalTee(HANDLER), W::RefIsNull,
            W::I32Eqz, W::If(BlockType::Empty), W::LocalGet(HANDLER),
        ]);
        for index in 0..count {
            code.extend(item(index));
        }
        code.extend([W::Call(call(owner, name, descriptor, linker)?), W::End, NO_REF, W::Return, W::End]);
    }

    // The SAX1 and SAX2 views share a parser, but subscriptions are
    // independent. SAX1 receives raw qualified names before SAX2 events.
    field(context, READER_SLOT, 0, code);
    code.extend([
        cast(reader),
        get(reader, DOCUMENT),
        W::LocalTee(HANDLER),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    for (kind, name, descriptor) in [
        (abi::START_DOCUMENT, "startDocument", "()V"),
        (abi::END_DOCUMENT, "endDocument", "()V"),
        (
            abi::START_ELEMENT,
            "startElement",
            "(Ljava/lang/String;Lorg/xml/sax/AttributeList;)V",
        ),
        (abi::END_ELEMENT, "endElement", "(Ljava/lang/String;)V"),
        (
            abi::PROCESSING_INSTRUCTION,
            "processingInstruction",
            TWO_STRINGS,
        ),
        (abi::TEXT, "characters", TEXT),
        (abi::IGNORABLE_WHITESPACE, "ignorableWhitespace", TEXT),
    ] {
        code.extend(case(kind));
        if kind == abi::START_DOCUMENT {
            code.extend([
                W::LocalGet(HANDLER),
                W::LocalGet(LOCATOR),
                W::Call(call(
                    SaxDocumentHandler,
                    "setDocumentLocator",
                    SET_LOCATOR,
                    linker,
                )?),
            ]);
        }
        code.push(W::LocalGet(HANDLER));
        match kind {
            abi::START_ELEMENT | abi::END_ELEMENT => {
                code.extend(item(2));
                if kind == abi::START_ELEMENT {
                    code.extend([
                        W::LocalGet(ITEMS),
                        W::StructNew(instance(SaxAttributesImpl, linker)),
                    ]);
                }
            }
            abi::PROCESSING_INSTRUCTION => {
                code.extend(item(0));
                code.extend(item(1));
            }
            abi::TEXT | abi::IGNORABLE_WHITESPACE => {
                code.extend(item(0));
                code.push(W::LocalSet(CHARS));
                code.extend(standard::text(CHARS, text, chars));
                code.extend([
                    W::LocalTee(CHARS),
                    W::I32Const(0),
                    W::LocalGet(CHARS),
                    cast(chars),
                    W::ArrayLen,
                ]);
            }
            _ => {}
        }
        code.extend([
            W::Call(call(SaxDocumentHandler, name, descriptor, linker)?),
            W::End,
        ]);
    }
    code.push(W::End);

    code.extend([
        W::LocalGet(KIND),
        W::I32Const(abi::COMMENT),
        W::I32Sub,
        W::I32Const(abi::END_CDATA - abi::COMMENT),
        W::I32LeU,
        W::LocalGet(KIND),
        W::I32Const(abi::START_ENTITY),
        W::I32Sub,
        W::I32Const(abi::END_DTD - abi::START_ENTITY),
        W::I32LeU,
        W::I32Or,
        W::If(BlockType::Result(PAYLOAD)),
    ]);
    field(context, READER_SLOT, 0, code);
    code.extend([cast(reader), get(reader, LEXICAL), W::Else]);
    field(context, READER_SLOT, 0, code);
    code.extend([
        cast(reader),
        get(reader, CONTENT),
        W::End,
        W::LocalTee(HANDLER),
        W::RefIsNull,
        W::If(BlockType::Empty),
        NO_REF,
        W::Return,
        W::End,
    ]);

    for (kind, name, descriptor, count) in [
        (abi::START_DOCUMENT, "startDocument", "()V", 0),
        (abi::END_DOCUMENT, "endDocument", "()V", 0),
        (abi::START_ELEMENT, "startElement", START_ELEMENT, 3),
        (abi::END_ELEMENT, "endElement", ELEMENT, 3),
        (
            abi::PROCESSING_INSTRUCTION,
            "processingInstruction",
            TWO_STRINGS,
            2,
        ),
        (abi::START_PREFIX, "startPrefixMapping", TWO_STRINGS, 2),
        (abi::SKIPPED_ENTITY, "skippedEntity", "(Ljava/lang/String;)V", 1),
        (
            abi::END_PREFIX,
            "endPrefixMapping",
            "(Ljava/lang/String;)V",
            1,
        ),
        (abi::TEXT, "characters", TEXT, 0),
        (abi::IGNORABLE_WHITESPACE, "ignorableWhitespace", TEXT, 0),
        (abi::COMMENT, "comment", TEXT, 0),
        (abi::START_CDATA, "startCDATA", "()V", 0),
        (abi::END_CDATA, "endCDATA", "()V", 0),
        (abi::START_ENTITY, "startEntity", "(Ljava/lang/String;)V", 1),
        (abi::END_ENTITY, "endEntity", "(Ljava/lang/String;)V", 1),
        (abi::START_DTD, "startDTD", ELEMENT, 3),
        (abi::END_DTD, "endDTD", "()V", 0),
    ] {
        code.extend(case(kind));
        if kind == abi::START_DOCUMENT {
            code.extend([
                W::LocalGet(HANDLER),
                W::LocalGet(LOCATOR),
                W::Call(call(
                    SaxContentHandler,
                    "setDocumentLocator",
                    SET_LOCATOR,
                    linker,
                )?),
            ]);
        }
        code.push(W::LocalGet(HANDLER));
        for argument in 0..count {
            code.extend(item(argument));
        }
        if kind == abi::START_ELEMENT {
            code.extend([
                W::LocalGet(ITEMS),
                W::StructNew(instance(SaxAttributesImpl, linker)),
            ]);
        } else if matches!(kind, abi::TEXT | abi::IGNORABLE_WHITESPACE | abi::COMMENT) {
            code.extend(item(0));
            code.push(W::LocalSet(CHARS));
            code.extend(standard::text(CHARS, text, chars));
            code.extend([
                W::LocalTee(CHARS),
                W::I32Const(0),
                W::LocalGet(CHARS),
                cast(chars),
                W::ArrayLen,
            ]);
        }
        let owner = if matches!(kind, abi::COMMENT..=abi::END_CDATA | abi::START_ENTITY..=abi::END_DTD)
        {
            SaxLexicalHandler
        } else {
            SaxContentHandler
        };
        code.extend([
            W::Call(call(owner, name, descriptor, linker)?),
            NO_REF,
            W::Return,
            W::End,
        ]);
    }
    code.extend([NO_REF, W::Return]);
    exceptions::close_catch(code);
    Ok(vec![PAYLOAD; 4])
}
