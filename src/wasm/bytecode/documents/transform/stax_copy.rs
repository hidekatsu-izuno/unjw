//! Identity copies between matching StAX cursors or matching event streams.
//! Neither endpoint is closed. Stop at the matching end tag for a subtree.
use super::*;

const READER: u32 = 5;
const WRITER: u32 = 6;
const EVENT: u32 = 7;
const KIND: u32 = 9;
const ENCODING: u32 = 10;
const VERSION: u32 = 11;
const INDEX: u32 = 14;
const DEPTH: u32 = 15;
const DOCUMENT: u32 = 16;
const TWO: &str = "(Ljava/lang/String;Ljava/lang/String;)V";
const THREE: &str = "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V";
const FOUR: &str = "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V";

fn call<R: Read + Seek>(
    api: Class,
    name: &str,
    desc: &str,
    linker: &mut Linker<R>,
) -> Result<W<'static>> {
    Ok(W::Call(virtual_call(
        Builtin::Document(api),
        name,
        desc,
        linker,
    )?))
}

pub(super) fn emit<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let source = instance(StaxSource, linker);
    let result = instance(StaxResult, linker);
    code.extend([
        W::LocalGet(2),
        W::RefTestNonNull(HeapType::Concrete(result)),
        W::If(BlockType::Empty),
    ]);
    // Without an explicit override the writer retains its own defaults.
    handle(class, 0, code);
    template("[C", linker, code)?;
    code.extend([
        W::Call(linker.import(Import::XmlOutputEncoding)),
        W::LocalSet(ENCODING),
    ]);
    wrap_string(ENCODING, linker, code);
    code.push(W::LocalSet(ENCODING));
    // StreamSource can feed the chosen writer without materializing a DOM.
    let stream = instance(StreamSource, linker);
    code.extend([
        W::LocalGet(1),
        W::RefTestNonNull(HeapType::Concrete(stream)),
        W::If(BlockType::Empty),
    ]);
    let factory = crate::wasm::bytecode::instant::static_call(
        class,
        Builtin::Document(XmlInputFactory),
        "newFactory",
        "()Ljavax/xml/stream/XMLInputFactory;",
        linker,
    )?;
    code.extend([W::Call(factory), W::LocalSet(EVENT)]);
    field(stream, CHAR_STREAM, 1, code);
    code.extend([
        W::LocalTee(READER),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
    ]);
    field(stream, BYTE_STREAM, 1, code);
    code.extend([W::LocalTee(READER), W::RefIsNull]);
    reject(TRANSFORM, linker, code);
    code.extend([
        W::LocalGet(EVENT),
        W::LocalGet(READER),
        call(
            XmlInputFactory,
            "createXMLStreamReader",
            "(Ljava/io/InputStream;)Ljavax/xml/stream/XMLStreamReader;",
            linker,
        )?,
        W::Else,
        W::LocalGet(EVENT),
        W::LocalGet(READER),
        call(
            XmlInputFactory,
            "createXMLStreamReader",
            "(Ljava/io/Reader;)Ljavax/xml/stream/XMLStreamReader;",
            linker,
        )?,
        W::End,
        W::LocalSet(READER),
    ]);
    field(result, 0, 2, code);
    code.extend([
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        NONE,
        W::LocalGet(READER),
        NONE,
        W::StructNew(source),
        W::Else,
        W::LocalGet(EVENT),
        W::LocalGet(READER),
        call(
            XmlInputFactory,
            "createXMLEventReader",
            "(Ljavax/xml/stream/XMLStreamReader;)Ljavax/xml/stream/XMLEventReader;",
            linker,
        )?,
        NONE,
        NONE,
        W::StructNew(source),
        W::End,
        W::LocalSet(1),
        W::End,
    ]);
    code.extend([
        W::LocalGet(1),
        W::RefTestNonNull(HeapType::Concrete(source)),
        W::I32Eqz,
    ]);
    reject(TRANSFORM, linker, code);
    field(source, 0, 1, code);
    code.extend([W::LocalTee(READER), W::RefIsNull, W::If(BlockType::Empty)]);
    field(source, 1, 1, code);
    code.push(W::LocalSet(READER));
    field(result, 1, 2, code);
    code.extend([W::LocalTee(WRITER), W::RefIsNull]);
    reject(TRANSFORM, linker, code);
    pump(false, linker, code)?;
    code.push(W::Else);
    field(result, 0, 2, code);
    code.extend([W::LocalTee(WRITER), W::RefIsNull]);
    reject(TRANSFORM, linker, code);
    pump(true, linker, code)?;
    code.extend([W::End, W::Return, W::End]);
    Ok(())
}

fn pump<R: Read + Seek>(
    events: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let (reader, writer) = if events {
        (XmlEventReader, XmlEventWriter)
    } else {
        (XmlStreamReader, XmlStreamWriter)
    };
    code.extend([
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(READER),
    ]);
    if events {
        code.extend([
            call(
                reader,
                "nextEvent",
                "()Ljavax/xml/stream/events/XMLEvent;",
                linker,
            )?,
            W::LocalTee(EVENT),
            call(XmlEvent, "getEventType", "()I", linker)?,
            W::LocalSet(KIND),
        ]);
        start_document(true, linker, code)?;
        code.extend([
            W::LocalGet(WRITER),
            W::LocalGet(EVENT),
            call(
                writer,
                "add",
                "(Ljavax/xml/stream/events/XMLEvent;)V",
                linker,
            )?,
        ]);
    } else {
        code.extend([
            call(reader, "getEventType", "()I", linker)?,
            W::LocalSet(KIND),
        ]);
        cursor(linker, code)?;
    }
    // DOCUMENT starts at zero. Remember when the document marker was seen.
    code.extend([
        W::LocalGet(KIND),
        W::I32Const(7),
        W::I32Eq,
        W::If(BlockType::Empty),
        W::I32Const(1),
        W::LocalSet(DOCUMENT),
        W::End,
        W::LocalGet(KIND),
        W::I32Const(1),
        W::I32Eq,
        W::LocalGet(DEPTH),
        W::I32Add,
        W::LocalGet(KIND),
        W::I32Const(2),
        W::I32Eq,
        W::I32Sub,
        W::LocalTee(DEPTH),
        W::LocalGet(DOCUMENT),
        W::I32Or,
        W::I32Eqz,
        W::BrIf(1),
        W::LocalGet(READER),
        call(reader, "hasNext", "()Z", linker)?,
        W::I32Eqz,
        W::BrIf(1),
    ]);
    if !events {
        code.extend([
            W::LocalGet(READER),
            call(reader, "next", "()I", linker)?,
            W::Drop,
        ]);
    }
    code.extend([
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(WRITER),
        call(writer, "flush", "()V", linker)?,
    ]);
    Ok(())
}

fn start_document<R: Read + Seek>(
    events: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let (input, api) = if events {
        (EVENT, XmlStartDocument)
    } else {
        (READER, XmlStreamReader)
    };
    code.extend([
        W::LocalGet(KIND),
        W::I32Const(7),
        W::I32Eq,
        W::If(BlockType::Empty),
        W::LocalGet(ENCODING),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    if !events {
        code.extend([
            W::LocalGet(WRITER),
            call(XmlStreamWriter, "writeStartDocument", "()V", linker)?,
        ]);
    }
    code.extend([
        W::Else,
        W::LocalGet(input),
        call(api, "getVersion", GET_STRING, linker)?,
        W::LocalTee(VERSION),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::Call(crate::wasm::bytecode::concat::word("1.0", linker)),
        W::LocalSet(VERSION),
        W::End,
    ]);
    if events {
        // Keep the input event immutable, including for user-provided readers.
        code.extend([
            W::I32Const(7),
            W::LocalGet(EVENT),
            call(
                XmlEvent,
                "getLocation",
                "()Ljavax/xml/stream/Location;",
                linker,
            )?,
            NONE,
            W::LocalGet(VERSION),
            W::LocalGet(ENCODING),
            NONE,
            NONE,
            NONE,
            W::I32Const(1),
        ]);
        for (name, shift) in [("isStandalone", 1), ("standaloneSet", 2)] {
            code.extend([
                W::LocalGet(EVENT),
                call(api, name, "()Z", linker)?,
                W::I32Const(shift),
                W::I32Shl,
                W::I32Or,
            ]);
        }
        code.extend([
            W::StructNew(instance(XmlStartDocumentImpl, linker)),
            W::LocalSet(EVENT),
        ]);
    } else {
        code.extend([
            W::LocalGet(WRITER),
            W::LocalGet(ENCODING),
            W::LocalGet(VERSION),
            call(XmlStreamWriter, "writeStartDocument", TWO, linker)?,
        ]);
    }
    code.extend([W::End, W::End]);
    Ok(())
}

fn cursor<R: Read + Seek>(linker: &mut Linker<R>, code: &mut Vec<W<'static>>) -> Result<()> {
    start_document(false, linker, code)?;
    for (kind, name, desc, args) in [
        (8, "writeEndDocument", "()V", &[][..]),
        (
            1,
            "writeStartElement",
            THREE,
            &["getPrefix", "getLocalName", "getNamespaceURI"][..],
        ),
        (2, "writeEndElement", "()V", &[][..]),
        (
            3,
            "writeProcessingInstruction",
            TWO,
            &["getPITarget", "getPIData"][..],
        ),
        (4, "writeCharacters", SET_STRING, &["getText"][..]),
        (5, "writeComment", SET_STRING, &["getText"][..]),
        (6, "writeCharacters", SET_STRING, &["getText"][..]),
        (11, "writeDTD", SET_STRING, &["getText"][..]),
        (12, "writeCData", SET_STRING, &["getText"][..]),
    ] {
        code.extend([
            W::LocalGet(KIND),
            W::I32Const(kind),
            W::I32Eq,
            W::If(BlockType::Empty),
            W::LocalGet(WRITER),
        ]);
        for arg in args {
            code.extend([
                W::LocalGet(READER),
                call(XmlStreamReader, arg, GET_STRING, linker)?,
            ]);
        }
        code.push(call(XmlStreamWriter, name, desc, linker)?);
        if kind == 1 {
            for (count, write, desc, fields) in [
                (
                    "getNamespaceCount",
                    "writeNamespace",
                    TWO,
                    &["getNamespacePrefix", "getNamespaceURI"][..],
                ),
                (
                    "getAttributeCount",
                    "writeAttribute",
                    FOUR,
                    &[
                        "getAttributePrefix",
                        "getAttributeNamespace",
                        "getAttributeLocalName",
                        "getAttributeValue",
                    ][..],
                ),
            ] {
                code.extend([
                    W::I32Const(0),
                    W::LocalSet(INDEX),
                    W::Block(BlockType::Empty),
                    W::Loop(BlockType::Empty),
                    W::LocalGet(INDEX),
                    W::LocalGet(READER),
                    call(XmlStreamReader, count, "()I", linker)?,
                    W::I32GeU,
                    W::BrIf(1),
                    W::LocalGet(WRITER),
                ]);
                for getter in fields {
                    code.extend([
                        W::LocalGet(READER),
                        W::LocalGet(INDEX),
                        call(XmlStreamReader, getter, "(I)Ljava/lang/String;", linker)?,
                    ]);
                }
                code.extend([
                    call(XmlStreamWriter, write, desc, linker)?,
                    W::LocalGet(INDEX),
                    W::I32Const(1),
                    W::I32Add,
                    W::LocalSet(INDEX),
                    W::Br(0),
                    W::End,
                    W::End,
                ]);
            }
        }
        code.push(W::End);
    }
    Ok(())
}
