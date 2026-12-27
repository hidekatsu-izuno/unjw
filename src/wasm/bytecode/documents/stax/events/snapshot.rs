//! Materialize each cursor position once so lookahead retains identity.
use super::*;
const INPUT: u32 = 1;
const EVENT_TYPE: u32 = 2;
const RESULT: u32 = 3;
const LOCATION_VALUE: u32 = 4;
const ATTR_LIST: u32 = 5;
const NS_LIST: u32 = 6;
const INDEX: u32 = 7;
const COUNT: u32 = 8;
const TEMP: u32 = 9;

fn read<R: Read + Seek>(
    name: &str,
    desc: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.push(W::LocalGet(INPUT));
    if desc.starts_with("(I") {
        code.push(W::LocalGet(INDEX));
    }
    code.push(W::Call(virtual_call(CURSOR, name, desc, linker)?));
    Ok(())
}
pub(super) fn capture<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    read("getEventType", "()I", linker, code)?;
    code.push(W::LocalSet(EVENT_TYPE));
    read("getLocation", LOCATION, linker, code)?;
    code.push(W::LocalSet(LOCATION_VALUE));
    for (kind, ty) in [
        (abi::START_DOCUMENT, XmlStartDocumentImpl),
        (abi::END_DOCUMENT, XmlEndDocumentImpl),
        (abi::START_ELEMENT, XmlStartElementImpl),
        (abi::END_ELEMENT, XmlEndElementImpl),
        (abi::CHARACTERS, XmlCharactersImpl),
        (abi::COMMENT, XmlCommentImpl),
        (abi::DTD, XmlDTDImpl),
        (abi::PROCESSING_INSTRUCTION, XmlProcessingInstructionImpl),
    ] {
        code.extend([
            W::LocalGet(EVENT_TYPE),
            W::I32Const(kind),
            W::I32Eq,
            W::If(BlockType::Empty),
            W::LocalGet(EVENT_TYPE),
            W::LocalGet(LOCATION_VALUE),
        ]);
        match kind {
            abi::START_ELEMENT | abi::END_ELEMENT => {
                read("getName", QNAME, linker, code)?;
                code.extend([NO_REF, NO_REF]);
                if kind == abi::START_ELEMENT {
                    collection(class, false, linker, code)?;
                } else {
                    code.push(NO_REF);
                }
                collection(class, true, linker, code)?;
                if kind == abi::START_ELEMENT {
                    // Keep custom NamespaceContext implementations intact.
                    read("getNamespaceContext", CONTEXT, linker, code)?;
                    let ctx = instance(XmlNamespaceContextImpl, linker);
                    code.extend([
                        W::LocalTee(TEMP),
                        W::RefTestNonNull(HeapType::Concrete(ctx)),
                        W::If(BlockType::Result(PAYLOAD)),
                    ]);
                    field(ctx, HANDLE, TEMP, code);
                    code.extend([
                        W::RefAsNonNull,
                        W::Call(linker.import(Import::StaxSnapshot)),
                        W::StructNew(ctx),
                        W::Else,
                        W::LocalGet(TEMP),
                        W::End,
                    ]);
                } else {
                    code.push(NO_REF);
                }
                code.push(W::I32Const(0));
            }
            abi::START_DOCUMENT => {
                code.push(NO_REF);
                read("getVersion", STRING, linker, code)?;
                read("getCharacterEncodingScheme", STRING, linker, code)?;
                code.extend([
                    W::LocalTee(TEMP),
                    NO_REF,
                    NO_REF,
                    NO_REF,
                    W::LocalGet(TEMP),
                    W::RefIsNull,
                    W::I32Eqz,
                ]);
                for (name, shift) in [("isStandalone", 1), ("standaloneSet", 2)] {
                    read(name, "()Z", linker, code)?;
                    code.extend([W::I32Const(shift), W::I32Shl, W::I32Or]);
                }
            }
            abi::CHARACTERS | abi::COMMENT | abi::DTD => {
                code.push(NO_REF);
                read("getText", STRING, linker, code)?;
                code.extend([NO_REF, NO_REF, NO_REF, NO_REF]);
                if kind == abi::CHARACTERS {
                    read("isWhiteSpace", "()Z", linker, code)?;
                } else {
                    code.push(W::I32Const(0));
                }
            }
            abi::PROCESSING_INSTRUCTION => {
                code.push(NO_REF);
                read("getPIData", STRING, linker, code)?;
                read("getPITarget", STRING, linker, code)?;
                code.extend([NO_REF, NO_REF, NO_REF, W::I32Const(0)]);
            }
            _ => code.extend([
                NO_REF,
                NO_REF,
                NO_REF,
                NO_REF,
                NO_REF,
                NO_REF,
                W::I32Const(0),
            ]),
        }
        code.extend([W::StructNew(instance(ty, linker)), W::LocalSet(RESULT)]);
        set(class, PENDING, W::LocalGet(RESULT), code);
        code.extend([W::LocalGet(RESULT), W::Return, W::End]);
    }
    throw(Builtin::Document(XmlStreamError), linker, code);
    Ok(vec![
        PAYLOAD,
        ValType::I32,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        ValType::I32,
        ValType::I32,
        PAYLOAD,
    ])
}

fn collection<R: Read + Seek>(
    class: u32,
    ns: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let local = if ns { NS_LIST } else { ATTR_LIST };
    let list = linker.builtin_instance(LIST);
    let ctor = linker
        .construct(
            class,
            &MethodRef {
                class: LIST.name().into(),
                name: "<init>".into(),
                descriptor: "()V".into(),
            },
            list,
            list,
        )?
        .expect("ArrayList constructor");
    code.extend([W::StructNewDefault(list), W::LocalTee(local), W::Call(ctor)]);
    read(
        if ns {
            "getNamespaceCount"
        } else {
            "getAttributeCount"
        },
        "()I",
        linker,
        code,
    )?;
    code.extend([
        W::LocalSet(COUNT),
        W::I32Const(0),
        W::LocalSet(INDEX),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(INDEX),
        W::LocalGet(COUNT),
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(local),
        W::I32Const(if ns { 13 } else { 10 }),
        W::LocalGet(LOCATION_VALUE),
    ]);
    if ns {
        code.push(W::Call(concat::word(
            "http://www.w3.org/2000/xmlns/",
            linker,
        )));
        read("getNamespacePrefix", INDEXED_STRING, linker, code)?;
        code.push(W::LocalTee(TEMP));
        qname::empty_if_null(TEMP, linker, code);
        code.extend([
            W::LocalTee(TEMP),
            W::Call(concat::word("xmlns", linker)),
            W::StructNew(instance(XmlQualifiedName, linker)),
        ]);
        read("getNamespaceURI", INDEXED_STRING, linker, code)?;
        code.extend([
            W::LocalGet(TEMP),
            W::Call(concat::word("CDATA", linker)),
            NO_REF,
            NO_REF,
            W::I32Const(0),
            W::StructNew(instance(XmlNamespaceImpl, linker)),
        ]);
    } else {
        read(
            "getAttributeName",
            "(I)Ljavax/xml/namespace/QName;",
            linker,
            code,
        )?;
        read("getAttributeValue", INDEXED_STRING, linker, code)?;
        read("getAttributeType", INDEXED_STRING, linker, code)?;
        code.extend([NO_REF, NO_REF, NO_REF]);
        read("isAttributeSpecified", "(I)Z", linker, code)?;
        code.push(W::StructNew(instance(XmlAttributeImpl, linker)));
    }
    code.extend([
        W::Call(virtual_call(LIST, "add", "(Ljava/lang/Object;)Z", linker)?),
        W::Drop,
        W::LocalGet(INDEX),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(INDEX),
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(local),
    ]);
    Ok(())
}
