//! Bidirectional SAX adapters. The SAX1-facing side forwards qualified names,
//! while the SAX2-facing side maintains an independent namespace context.
use super::*;

const PARSER_SLOT: u32 = 6;
const NS: u32 = 7;
const LOCATOR: u32 = 8;
const PREFIXES: &str = "http://xml.org/sax/features/namespace-prefixes";
const NAMESPACES: &str = "http://xml.org/sax/features/namespaces";
const URIS: &str = "http://xml.org/sax/features/xmlns-uris";
const NS_FLAG: i32 = 1;
const PREFIX_FLAG: i32 = 2;
const URIS_FLAG: i32 = 4;

pub(super) fn emit<R: Read + Seek>(
    class: u32,
    owner: Class,
    n: &str,
    d: &str,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let old = owner == SaxXmlReaderAdapter;
    let source = if old { 0 } else { PARSER_SLOT };
    let handler = if old { 1 } else { CONTENT };
    if n == "<init>" {
        if d == "()V" {
            let (factory, name, ty) = if old {
                (SaxXmlReaderFactory, "createXMLReader", READER)
            } else {
                (SaxParserFactory, "makeParser", PARSER_TYPE)
            };
            if !old {
                c.push(W::Block(BlockType::Empty));
                exceptions::open_catch(c);
            }
            c.extend([
                W::Call(static_call(class, Builtin::Document(factory), name, ty, l)?),
                W::LocalSet(1),
            ]);
            if !old {
                c.push(W::Br(2));
                exceptions::close_catch(c);
                c.push(W::Drop);
                parse_error::throw_message(
                    l.exception(Builtin::Document(SaxError)),
                    word("Cannot create a SAX1 parser", l),
                    c,
                );
                c.push(W::End);
            }
        }
        nonnull_with(1, Builtin::NullPointerException, l, c);
        write(class, 0, source, W::LocalGet(1), c);
        if !old {
            write(class, 0, OPTIONS, W::I32Const(NS_FLAG), c);
            let ns = instance(SaxNamespaceSupport, l);
            let ctor = l
                .construct(
                    class,
                    &MethodRef {
                        class: SaxNamespaceSupport.name().into(),
                        name: "<init>".into(),
                        descriptor: "()V".into(),
                    },
                    ns,
                    ns,
                )?
                .expect("namespace support constructor");
            c.extend([W::StructNewDefault(ns), W::LocalTee(1), W::Call(ctor)]);
            write(class, 0, NS, W::LocalGet(1), c);
        }
        return Ok(if d == "()V" { vec![PAYLOAD] } else { vec![] });
    }
    if let Some((_, _, slot)) = HANDLERS.into_iter().find(|(name, _, _)| *name == n) {
        if old {
            field(class, source, 0, c);
            c.extend([W::LocalGet(1), W::Call(call(SaxReader, n, d, l)?)]);
        } else {
            write(class, 0, slot, W::LocalGet(1), c);
        }
        return Ok(vec![]);
    }
    match n {
        "setLocale" => throw(Builtin::Document(SaxNotSupported), l, c),
        "setDocumentHandler" | "setContentHandler" => write(class, 0, handler, W::LocalGet(1), c),
        "getContentHandler" => field(class, CONTENT, 0, c),
        "getEntityResolver" => field(class, RESOLVER, 0, c),
        "getDTDHandler" => field(class, DTD, 0, c),
        "getErrorHandler" => field(class, ERRORS, 0, c),
        "startPrefixMapping" | "endPrefixMapping" | "skippedEntity" => {}
        "getProperty" | "setProperty" => unknown("Property: ", l, c),
        "getFeature" | "setFeature" => feature(class, n == "setFeature", l, c),
        "parse" if d == URI_PARSE => {
            parse_uri(if old { SaxLegacyParser } else { SaxReader }, l, c)?
        }
        "parse" if old => {
            for (feature, value) in [(PREFIXES, 1), (NAMESPACES, 0)] {
                if value == 0 {
                    c.push(W::Block(BlockType::Empty));
                    exceptions::open_catch(c);
                }
                field(class, source, 0, c);
                c.extend([
                    word(feature, l),
                    W::I32Const(value),
                    W::Call(call(SaxReader, "setFeature", SET_FEATURE, l)?),
                ]);
                if value == 0 {
                    c.push(W::Br(2));
                    exceptions::close_catch(c);
                    c.extend([
                        W::LocalTee(2),
                        W::RefTestNonNull(HeapType::Concrete(
                            l.exception(Builtin::Document(SaxError)),
                        )),
                        W::BrIf(0),
                        W::LocalGet(2),
                        W::Throw(exceptions::TAG),
                        W::End,
                    ]);
                }
            }
            field(class, source, 0, c);
            c.extend([
                W::LocalGet(0),
                W::Call(call(SaxReader, "setContentHandler", SET_CONTENT, l)?),
            ]);
            field(class, source, 0, c);
            c.extend([W::LocalGet(1), W::Call(call(SaxReader, n, d, l)?)]);
            return Ok(vec![PAYLOAD]);
        }
        "parse" => {
            field(class, PARSING, 0, c);
            c.push(W::If(BlockType::Empty));
            throw(Builtin::Document(SaxError), l, c);
            c.push(W::End);
            field(class, NS, 0, c);
            c.push(W::Call(call(SaxNamespaceSupport, "reset", "()V", l)?));
            flag(class, URIS_FLAG, c);
            c.push(W::If(BlockType::Empty));
            field(class, NS, 0, c);
            c.extend([
                W::I32Const(1),
                W::Call(call(
                    SaxNamespaceSupport,
                    "setNamespaceDeclUris",
                    "(Z)V",
                    l,
                )?),
                W::End,
            ]);
            for (name, ty, slot) in HANDLERS {
                field(class, slot, 0, c);
                c.extend([W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty)]);
                field(class, source, 0, c);
                field(class, slot, 0, c);
                c.extend([W::Call(call(SaxLegacyParser, name, ty, l)?), W::End]);
            }
            field(class, source, 0, c);
            c.extend([
                W::LocalGet(0),
                W::Call(call(
                    SaxLegacyParser,
                    "setDocumentHandler",
                    SET_DOCUMENT,
                    l,
                )?),
            ]);
            write(class, 0, PARSING, W::I32Const(1), c);
            exceptions::open_catch(c);
            field(class, source, 0, c);
            c.extend([W::LocalGet(1), W::Call(call(SaxLegacyParser, n, d, l)?)]);
            write(class, 0, PARSING, W::I32Const(0), c);
            c.push(W::Return);
            exceptions::close_catch(c);
            write(class, 0, PARSING, W::I32Const(0), c);
            c.push(W::Throw(exceptions::TAG));
        }
        "startElement" | "endElement" if !old => return element(class, n == "startElement", l, c),
        _ => {
            if !old && n == "setDocumentLocator" {
                write(class, 0, LOCATOR, W::LocalGet(1), c);
            }
            field(class, handler, 0, c);
            c.extend([W::RefIsNull, W::If(BlockType::Empty), W::Return, W::End]);
            field(class, handler, 0, c);
            let mut target = d;
            match n {
                "startElement" => {
                    c.extend([
                        W::LocalGet(3),
                        W::LocalGet(4),
                        W::StructNew(instance(SaxLegacyAttributes, l)),
                    ]);
                    target = OLD_START;
                }
                "endElement" => {
                    c.push(W::LocalGet(3));
                    target = URI_PARSE;
                }
                "characters" | "ignorableWhitespace" => {
                    c.extend([W::LocalGet(1), W::LocalGet(2), W::LocalGet(3)])
                }
                "processingInstruction" => c.extend([W::LocalGet(1), W::LocalGet(2)]),
                "setDocumentLocator" => c.push(W::LocalGet(1)),
                _ => {}
            }
            c.push(W::Call(call(
                if old {
                    SaxDocumentHandler
                } else {
                    SaxContentHandler
                },
                n,
                target,
                l,
            )?));
        }
    }
    Ok(vec![])
}

fn flag(class: u32, mask: i32, c: &mut Vec<W<'static>>) {
    field(class, OPTIONS, 0, c);
    c.extend([W::I32Const(mask), W::I32And, W::I32Eqz, W::I32Eqz]);
}
fn unknown<R: Read + Seek>(prefix: &str, l: &mut Linker<R>, c: &mut Vec<W<'static>>) {
    c.extend([word(prefix, l), W::LocalGet(1)]);
    c.extend([W::Call(l.concatenate_strings(2)), W::LocalSet(1)]);
    parse_error::throw_message(
        l.exception(Builtin::Document(SaxNotRecognized)),
        W::LocalGet(1),
        c,
    );
}
fn feature<R: Read + Seek>(class: u32, set: bool, l: &mut Linker<R>, c: &mut Vec<W<'static>>) {
    nonnull_with(1, Builtin::NullPointerException, l, c);
    for (name, mask) in [
        (NAMESPACES, NS_FLAG),
        (PREFIXES, PREFIX_FLAG),
        (URIS, URIS_FLAG),
    ] {
        c.extend([
            word(name, l),
            W::LocalGet(1),
            W::Call(l.string_equals()),
            W::If(BlockType::Empty),
        ]);
        if set {
            field(class, PARSING, 0, c);
            c.push(W::If(BlockType::Empty));
            throw(Builtin::Document(SaxNotSupported), l, c);
            c.push(W::End);
            c.extend([W::LocalGet(0), cast(class)]);
            field(class, OPTIONS, 0, c);
            c.extend([
                W::I32Const(!mask),
                W::I32And,
                W::LocalGet(2),
                W::I32Const(mask),
                W::I32Mul,
                W::I32Or,
                W::StructSet {
                    struct_type_index: class,
                    field_index: OPTIONS,
                },
            ]);
            if mask != URIS_FLAG {
                flag(class, NS_FLAG | PREFIX_FLAG, c);
                c.extend([
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                    W::LocalGet(0),
                    cast(class),
                ]);
                field(class, OPTIONS, 0, c);
                c.extend([
                    W::I32Const((NS_FLAG | PREFIX_FLAG) ^ mask),
                    W::I32Or,
                    W::StructSet {
                        struct_type_index: class,
                        field_index: OPTIONS,
                    },
                    W::End,
                ]);
            }
        } else {
            flag(class, mask, c);
        }
        c.extend([W::Return, W::End]);
    }
    unknown("Feature: ", l, c);
}

const INDEX: u32 = 3;
const QNAME: u32 = 4;
const PREFIX: u32 = 5;
const RESULT: u32 = 6;
const NAMES: u32 = 7;
const URI: u32 = 8;
const LOCAL: u32 = 9;
const ENUM: u32 = 10;
const VALUE: u32 = 11;
const DECL: u32 = 12;

fn element<R: Read + Seek>(
    class: u32,
    start: bool,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let strings = l.classes.load("[Ljava/lang/String;")?;
    c.extend([
        W::I32Const(3),
        W::ArrayNewDefault(strings),
        W::LocalSet(NAMES),
    ]);
    if start {
        c.extend([
            W::StructNewDefault(instance(SaxHelperAttributes, l)),
            W::LocalSet(RESULT),
        ]);
        flag(class, NS_FLAG, c);
        c.push(W::If(BlockType::Empty));
        field(class, NS, 0, c);
        c.push(W::Call(call(SaxNamespaceSupport, "pushContext", "()V", l)?));
        attrs(class, true, strings, l, c)?;
        c.push(W::End);
        attrs(class, false, strings, l, c)?;
    }
    c.extend([W::LocalGet(1), W::LocalSet(QNAME)]);
    resolve(class, false, strings, l, c)?;
    field(class, CONTENT, 0, c);
    c.extend([W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty)]);
    field(class, CONTENT, 0, c);
    c.extend([W::LocalGet(URI), W::LocalGet(LOCAL), W::LocalGet(1)]);
    if start {
        c.extend([
            W::LocalGet(RESULT),
            W::Call(call(SaxContentHandler, "startElement", START_ELEMENT, l)?),
        ]);
    } else {
        c.push(W::Call(call(SaxContentHandler, "endElement", ELEMENT, l)?));
        flag(class, NS_FLAG, c);
        c.push(W::If(BlockType::Empty));
        let en = Builtin::Collections(crate::wasm::bytecode::collections::Class::Enumeration);
        field(class, NS, 0, c);
        c.extend([
            W::Call(call(
                SaxNamespaceSupport,
                "getDeclaredPrefixes",
                "()Ljava/util/Enumeration;",
                l,
            )?),
            W::LocalSet(ENUM),
            W::Block(BlockType::Empty),
            W::Loop(BlockType::Empty),
            W::LocalGet(ENUM),
            W::Call(virtual_call(en, "hasMoreElements", "()Z", l)?),
            W::I32Eqz,
            W::BrIf(1),
        ]);
        field(class, CONTENT, 0, c);
        c.extend([
            W::LocalGet(ENUM),
            W::Call(virtual_call(en, "nextElement", "()Ljava/lang/Object;", l)?),
            W::Call(call(SaxContentHandler, "endPrefixMapping", URI_PARSE, l)?),
            W::Br(0),
            W::End,
            W::End,
            W::End,
        ]);
    }
    c.push(W::End);
    if !start {
        flag(class, NS_FLAG, c);
        c.push(W::If(BlockType::Empty));
        field(class, NS, 0, c);
        c.extend([
            W::Call(call(SaxNamespaceSupport, "popContext", "()V", l)?),
            W::End,
        ]);
    }
    let mut locals = if start { vec![] } else { vec![PAYLOAD] };
    locals.push(ValType::I32);
    locals.extend([PAYLOAD; 8]);
    locals.push(ValType::I32);
    Ok(locals)
}

fn attrs<R: Read + Seek>(
    class: u32,
    declarations: bool,
    strings: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    c.extend([
        W::I32Const(0),
        W::LocalSet(INDEX),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(INDEX),
        W::LocalGet(2),
        W::Call(call(SaxAttributeList, "getLength", "()I", l)?),
        W::I32GeS,
        W::BrIf(1),
        W::LocalGet(2),
        W::LocalGet(INDEX),
        W::Call(call(SaxAttributeList, "getName", READ_INDEX, l)?),
        W::LocalSet(QNAME),
        W::LocalGet(2),
        W::LocalGet(INDEX),
        W::Call(call(SaxAttributeList, "getValue", READ_INDEX, l)?),
        W::LocalSet(VALUE),
        W::LocalGet(QNAME),
        word("xmlns:", l),
        W::Call(virtual_call(
            Builtin::String,
            "startsWith",
            "(Ljava/lang/String;)Z",
            l,
        )?),
        W::If(BlockType::Result(PAYLOAD)),
        W::LocalGet(QNAME),
        W::I32Const(6),
        W::Call(virtual_call(Builtin::String, "substring", READ_INDEX, l)?),
        W::Else,
        W::LocalGet(QNAME),
        word("xmlns", l),
        W::Call(l.string_equals()),
        W::If(BlockType::Result(PAYLOAD)),
        word("", l),
        W::Else,
        NO_REF,
        W::End,
        W::End,
        W::LocalTee(PREFIX),
        W::RefIsNull,
        W::I32Eqz,
    ]);
    flag(class, NS_FLAG, c);
    c.extend([W::I32And, W::LocalSet(DECL)]);
    if declarations {
        c.extend([W::LocalGet(DECL), W::If(BlockType::Empty)]);
        field(class, NS, 0, c);
        c.extend([
            W::LocalGet(PREFIX),
            W::LocalGet(VALUE),
            W::Call(call(
                SaxNamespaceSupport,
                "declarePrefix",
                "(Ljava/lang/String;Ljava/lang/String;)Z",
                l,
            )?),
            W::If(BlockType::Empty),
        ]);
        field(class, CONTENT, 0, c);
        c.extend([W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty)]);
        field(class, CONTENT, 0, c);
        c.extend([
            W::LocalGet(PREFIX),
            W::LocalGet(VALUE),
            W::Call(call(
                SaxContentHandler,
                "startPrefixMapping",
                TWO_STRINGS,
                l,
            )?),
            W::End,
            W::End,
            W::End,
        ]);
    } else {
        flag(class, PREFIX_FLAG, c);
        c.extend([
            W::LocalGet(DECL),
            W::I32Eqz,
            W::I32Or,
            W::If(BlockType::Empty),
            W::LocalGet(DECL),
            W::If(BlockType::Empty),
        ]);
        flag(class, URIS_FLAG, c);
        c.extend([
            W::If(BlockType::Empty),
            word("http://www.w3.org/XML/1998/namespace", l),
            W::LocalSet(URI),
            W::LocalGet(PREFIX),
            W::LocalSet(LOCAL),
            W::Else,
            word("", l),
            W::LocalTee(URI),
            W::LocalSet(LOCAL),
            W::End,
            W::Else,
        ]);
        resolve(class, true, strings, l, c)?;
        c.extend([W::End,W::LocalGet(RESULT),W::LocalGet(URI),W::LocalGet(LOCAL),W::LocalGet(QNAME),
        W::LocalGet(2),W::LocalGet(INDEX),W::Call(call(SaxAttributeList,"getType",READ_INDEX,l)?),
        W::LocalGet(VALUE),W::Call(call(SaxHelperAttributes,"addAttribute","(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V",l)?),W::End]);
    }
    c.extend([
        W::LocalGet(INDEX),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(INDEX),
        W::Br(0),
        W::End,
        W::End,
    ]);
    Ok(())
}

fn resolve<R: Read + Seek>(
    class: u32,
    attr: bool,
    strings: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    c.extend([word("", l), W::LocalTee(URI), W::LocalSet(LOCAL)]);
    flag(class, NS_FLAG, c);
    c.push(W::If(BlockType::Empty));
    field(class, NS, 0, c);
    c.extend([
        W::LocalGet(QNAME),
        W::LocalGet(NAMES),
        W::I32Const(i32::from(attr)),
        W::Call(call(
            SaxNamespaceSupport,
            "processName",
            "(Ljava/lang/String;[Ljava/lang/String;Z)[Ljava/lang/String;",
            l,
        )?),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    if attr {
        c.extend([W::LocalGet(QNAME), W::LocalSet(LOCAL)]);
    }
    field(class, ERRORS, 0, c);
    c.extend([W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty)]);
    let ty = instance(SaxParsingError, l);
    let ctor = l
        .construct(
            class,
            &MethodRef {
                class: SaxParsingError.name().into(),
                name: "<init>".into(),
                descriptor: "(Ljava/lang/String;Lorg/xml/sax/Locator;)V".into(),
            },
            ty,
            ty,
        )?
        .expect("SAXParseException");
    c.extend([
        W::StructNewDefault(ty),
        W::LocalTee(ENUM),
        word("Undeclared prefix: ", l),
        W::LocalGet(QNAME),
        W::Call(l.concatenate_strings(2)),
    ]);
    field(class, LOCATOR, 0, c);
    c.push(W::Call(ctor));
    field(class, ERRORS, 0, c);
    c.extend([
        W::LocalGet(ENUM),
        W::Call(call(SaxErrorHandler, "error", ERROR, l)?),
        W::End,
        W::Else,
    ]);
    for (i, slot) in [(0, URI), (1, LOCAL)] {
        c.extend([
            W::LocalGet(NAMES),
            cast(strings),
            W::I32Const(i),
            W::ArrayGet(strings),
            W::LocalSet(slot),
        ]);
    }
    c.extend([W::End, W::End]);
    Ok(())
}
