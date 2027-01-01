//! SAX adapters share the event tree builder with validation. Each handler
//! owns its transformer (or factory), system ID and destination.
use super::*;
use crate::wasm::archive_runtime::stax::{END_DOCUMENT, START_DOCUMENT};

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode::documents) enum Factory {
    Source,
    Templates,
    Identity,
    Compiler,
    FilterSource,
    FilterTemplates,
}

const RUN: &str = "(Ljavax/xml/transform/Source;Ljavax/xml/transform/Result;)V";

pub(super) fn create<R: Read + Seek>(
    kind: Factory,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    use self::Factory::*;
    let filter = matches!(kind, FilterSource | FilterTemplates);
    if filter {
        c.extend([NONE, NONE, NONE, NONE, NONE]);
    } else {
        c.extend([
            NO_HANDLE,
            W::I32Const(START_DOCUMENT),
            NONE,
            NONE,
            NONE,
            NONE,
            W::Call(l.import(Import::XmlSchemaEvent)),
            NONE,
            W::I32Const(0),
            NONE,
        ]);
    }
    match kind {
        Compiler => c.push(W::LocalGet(0)),
        Templates | FilterTemplates => c.extend([
            W::LocalGet(1),
            W::Call(virtual_call(
                Builtin::Document(Class::Templates),
                "newTransformer",
                "()Ljavax/xml/transform/Transformer;",
                l,
            )?),
        ]),
        _ => {
            c.push(W::LocalGet(0));
            let desc = if matches!(kind, Identity) {
                "()Ljavax/xml/transform/Transformer;"
            } else {
                c.push(W::LocalGet(1));
                "(Ljavax/xml/transform/Source;)Ljavax/xml/transform/Transformer;"
            };
            c.push(W::Call(virtual_call(
                Builtin::Document(TransformFactory),
                "newTransformer",
                desc,
                l,
            )?));
        }
    }
    let ty = if filter {
        TransformFilter
    } else {
        c.push(NONE);
        if matches!(kind, Compiler) {
            TemplatesSink
        } else {
            TransformSink
        }
    };
    c.push(W::StructNew(instance(ty, l)));
    Ok(())
}

pub(super) fn finish<R: Read + Seek>(
    class: u32,
    compile: bool,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    if compile {
        c.extend([W::LocalGet(0), cast(class)]);
    }
    field(class, 4, 0, c);
    field(class, 0, 0, c);
    c.extend([
        W::I32Const(END_DOCUMENT),
        NONE,
        NONE,
        NONE,
        NONE,
        W::Call(l.import(Import::XmlSchemaEvent)),
    ]);
    dom::new_document(l, c)?;
    field(class, 3, 0, c);
    c.push(W::StructNew(instance(DomSource, l)));
    if compile {
        c.extend([
            W::Call(virtual_call(
                Builtin::Document(TransformFactory),
                "newTemplates",
                "(Ljavax/xml/transform/Source;)Ljavax/xml/transform/Templates;",
                l,
            )?),
            store(class, 5),
        ]);
    } else {
        field(class, 5, 0, c);
        c.push(W::Call(virtual_call(
            Builtin::Document(Transformer),
            "transform",
            RUN,
            l,
        )?));
    }
    Ok(())
}

pub(super) fn parse<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    field(class, 5, 0, c);
    field(class, 4, 0, c);
    c.extend([W::LocalGet(1), W::StructNew(instance(SaxSource, l))]);
    field(class, 0, 0, c);
    c.extend([
        NONE,
        NONE,
        W::StructNew(instance(SaxResult, l)),
        W::Call(virtual_call(
            Builtin::Document(Transformer),
            "transform",
            RUN,
            l,
        )?),
    ]);
    Ok(())
}

// Keep the reader's lexical events intact for an identity SAX pipeline.
pub(super) fn identity<R: Read + Seek>(l: &mut Linker<R>, c: &mut Vec<W<'static>>) -> Result<()> {
    let source = instance(SaxSource, l);
    let result = instance(SaxResult, l);
    let reader = Builtin::Document(SaxReader);
    c.extend([
        W::LocalGet(1),
        W::RefTestNonNull(HeapType::Concrete(source)),
        W::LocalGet(2),
        W::RefTestNonNull(HeapType::Concrete(result)),
        W::I32And,
        W::If(BlockType::Empty),
    ]);
    field(source, 0, 1, c);
    c.extend([
        W::LocalTee(5),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    field(result, 0, 2, c);
    c.push(W::RefIsNull);
    reject(TRANSFORM, l, c);
    c.push(W::LocalGet(5));
    field(result, 0, 2, c);
    c.push(W::Call(virtual_call(
        reader,
        "setContentHandler",
        "(Lorg/xml/sax/ContentHandler;)V",
        l,
    )?));
    field(result, 1, 2, c);
    c.extend([
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(5),
        literal("http://xml.org/sax/properties/lexical-handler", l),
    ]);
    field(result, 1, 2, c);
    c.extend([
        W::Call(virtual_call(
            reader,
            "setProperty",
            "(Ljava/lang/String;Ljava/lang/Object;)V",
            l,
        )?),
        W::End,
        W::LocalGet(5),
    ]);
    field(source, 1, 1, c);
    c.extend([
        W::Call(virtual_call(
            reader,
            "parse",
            "(Lorg/xml/sax/InputSource;)V",
            l,
        )?),
        W::Return,
        W::End,
        W::End,
    ]);
    Ok(())
}
