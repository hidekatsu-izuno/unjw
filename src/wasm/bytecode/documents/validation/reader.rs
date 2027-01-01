//! Consume the actual reader's SAX events, including filtered or synthetic data.
use super::*;
pub(super) use crate::wasm::archive_runtime::stax::{
    CHARACTERS, END_ELEMENT, PROCESSING_INSTRUCTION, SAX_PREFIX_MAPPING as MAPPING, START_ELEMENT,
};
use crate::wasm::archive_runtime::stax::{END_DOCUMENT, SAX_ATTRIBUTE, START_DOCUMENT};

// Reuse the StAX scratch area. The source can only use one of the two.
pub(super) const READER: u32 = stax::READER;
const SINK: u32 = stax::CURSOR;
const ERROR: Builtin = Builtin::Document(SaxError);

pub(super) fn parse<R: Read + Seek>(
    class: u32,
    validating: bool,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let reader = Builtin::Document(SaxReader);
    start(SINK, validating, l, c);
    // Both the factory and validator store their error handler in field 0.
    // Without one, recoverable parser errors also terminate validation.
    c.push(W::LocalGet(READER));
    field(class, 0, 0, c);
    c.extend([
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        W::LocalGet(SINK),
        W::Else,
    ]);
    field(class, 0, 0, c);
    c.extend([
        W::End,
        W::Call(virtual_call(
            reader,
            "setErrorHandler",
            "(Lorg/xml/sax/ErrorHandler;)V",
            l,
        )?),
    ]);
    // SchemaFactory leaves the explicit reader's entity resolver alone.
    if validating {
        c.push(W::LocalGet(READER));
        field(class, 2, 0, c);
        c.extend([
            W::StructNew(instance(SchemaEntityResolver, l)),
            W::Call(virtual_call(
                reader,
                "setEntityResolver",
                "(Lorg/xml/sax/EntityResolver;)V",
                l,
            )?),
        ]);
    }
    finish(READER, 1, SINK, stax::TREE, ERROR, l, c)
}

pub(super) fn start<R: Read + Seek>(local: u32, validating: bool, l: &mut Linker<R>, c: &mut Vec<W<'static>>) {
    let sink = instance(SchemaEventSink, l);
    let event = l.import(Import::XmlSchemaEvent);
    c.extend([
        W::RefNull(RefType::EXTERNREF.heap_type),
        W::I32Const(START_DOCUMENT),
        NONE,
        NONE,
        NONE,
        NONE,
        W::Call(event),
        NONE,
        W::I32Const(i32::from(validating)),
        W::StructNew(sink),
        W::LocalSet(local),
    ]);
}

// The application reader owns parsing and may filter or synthesize events.
// Return the completed DOM handle, without parsing the input a second time.
pub(in crate::wasm::bytecode::documents) fn transform<R: Read + Seek>(
    reader: u32,
    input: u32,
    sink: u32,
    result: u32,
    error: Builtin,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    start(sink, false, l, c);
    finish(reader, input, sink, result, error, l, c)
}

fn finish<R: Read + Seek>(
    reader_local: u32,
    input: u32,
    local: u32,
    result: u32,
    error: Builtin,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let reader = Builtin::Document(SaxReader);
    for (method, desc) in [
        ("setContentHandler", "(Lorg/xml/sax/ContentHandler;)V"),
        ("setDTDHandler", "(Lorg/xml/sax/DTDHandler;)V"),
    ] {
        c.extend([
            W::LocalGet(reader_local),
            W::LocalGet(local),
            W::Call(virtual_call(reader, method, desc, l)?),
        ]);
    }
    c.extend([
        W::LocalGet(reader_local),
        W::LocalGet(input),
        W::Call(virtual_call(
            reader,
            "parse",
            "(Lorg/xml/sax/InputSource;)V",
            l,
        )?),
    ]);
    field(instance(SchemaEventSink, l), 0, local, c);
    c.extend([
        W::I32Const(END_DOCUMENT),
        NONE,
        NONE,
        NONE,
        NONE,
        W::Call(l.import(Import::XmlSchemaEvent)),
        W::LocalTee(result),
        W::RefIsNull,
    ]);
    reject(error, l, c);
    c.push(W::LocalGet(result));
    Ok(())
}

pub(super) fn event<R: Read + Seek>(
    kind: i32,
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    if kind == CHARACTERS {
        // A surrogate pair may cross callbacks. Keep the UTF-16 code units
        // intact, and avoid allocating a temporary Java String per chunk.
        streams::handle(class, 0, c);
        c.extend([
            W::LocalGet(1),
            cast(l.classes.load("[C")?),
            W::LocalGet(2),
            W::LocalGet(3),
            W::Call(l.import(Import::XmlSchemaText)),
            W::I32Eqz,
        ]);
        reject(ERROR, l, c);
        return Ok(vec![]);
    }
    if matches!(kind, START_ELEMENT | END_ELEMENT) {
        mark(class, kind == END_ELEMENT, l, c)?;
    }
    let send = l.import(Import::XmlSchemaEvent);
    field(class, 0, 0, c);
    c.push(W::I32Const(
        if matches!(kind, START_ELEMENT | END_ELEMENT) {
            -kind
        } else {
            kind
        },
    ));
    let mut locals = if kind == END_ELEMENT {
        vec![PAYLOAD]
    } else {
        vec![]
    };
    match kind {
        MAPPING => {
            transform::chars(1, true, l, c)?;
            c.push(NONE);
            transform::chars(2, true, l, c)?;
            c.push(NONE);
        }
        PROCESSING_INSTRUCTION => {
            c.push(NONE);
            transform::chars(1, true, l, c)?;
            c.push(NONE);
            transform::chars(2, true, l, c)?;
        }
        START_ELEMENT | END_ELEMENT => {
            // SAX already supplies the qualified name, including any prefix.
            transform::chars(3, true, l, c)?;
            transform::chars(2, true, l, c)?;
            transform::chars(1, true, l, c)?;
            c.push(NONE);
        }
        _ => unreachable!(),
    }
    c.extend([W::Call(send), W::RefIsNull]);
    reject(ERROR, l, c);
    if kind == START_ELEMENT {
        let attrs = Builtin::Document(SaxAttributes);
        locals.extend([ValType::I32, ValType::I32, PAYLOAD]);
        c.extend([
            W::LocalGet(4),
            W::Call(virtual_call(attrs, "getLength", "()I", l)?),
            W::LocalSet(6),
            W::Block(BlockType::Empty),
            W::Loop(BlockType::Empty),
            W::LocalGet(5),
            W::LocalGet(6),
            W::I32GeS,
            W::BrIf(1),
        ]);
        field(class, 0, 0, c);
        c.push(W::I32Const(SAX_ATTRIBUTE));
        for getter in ["getQName", "getLocalName", "getURI", "getValue"] {
            c.extend([
                W::LocalGet(4),
                W::LocalGet(5),
                W::Call(virtual_call(attrs, getter, "(I)Ljava/lang/String;", l)?),
                W::LocalSet(7),
            ]);
            transform::chars(7, true, l, c)?;
        }
        c.extend([W::Call(send), W::RefIsNull]);
        reject(ERROR, l, c);
        c.extend([
            W::LocalGet(5),
            W::I32Const(1),
            W::I32Add,
            W::LocalSet(5),
            W::Br(0),
            W::End,
            W::End,
        ]);
    }
    Ok(locals)
}

// A SAX Locator is mutable and is only valid during a callback. Snapshot
// both ends so datatype errors point to the closing tag, not the next event.
fn mark<R: Read + Seek>(
    class: u32,
    closing: bool,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let locator = Builtin::Document(SaxLocator);
    let scratch = if closing { 4 } else { 7 };
    field(class, 2, 0, c);
    c.push(W::If(BlockType::Empty));
    streams::handle(class, 0, c);
    c.push(W::I32Const(i32::from(closing)));
    for (name, desc) in [
        ("getLineNumber", "()I"),
        ("getColumnNumber", "()I"),
        ("getPublicId", "()Ljava/lang/String;"),
        ("getSystemId", "()Ljava/lang/String;"),
    ] {
        let number = desc == "()I";
        field(class, 1, 0, c);
        c.extend([
            W::RefIsNull,
            W::If(BlockType::Result(if number {
                ValType::I32
            } else {
                PAYLOAD
            })),
            if number { W::I32Const(-1) } else { NONE },
            W::Else,
        ]);
        field(class, 1, 0, c);
        c.extend([W::Call(virtual_call(locator, name, desc, l)?), W::End]);
        if !number {
            c.push(W::LocalSet(scratch));
            transform::chars(scratch, true, l, c)?;
        }
    }
    c.extend([W::Call(l.import(Import::XmlSchemaMark)), W::End]);
    Ok(())
}
