//! The immutable javax.xml.namespace.QName value.

use super::*;

const URI: u32 = 0;
const LOCAL: u32 = 1;
const PREFIX: u32 = 2;
const VALUE_OF: &str = "(Ljava/lang/String;)Ljavax/xml/namespace/QName;";
const EQUALS: &str = "(Ljava/lang/Object;)Z";

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode::documents) enum Method {
    Construct(u32),
    Get(u32),
    Equals,
    Hash,
    Display,
    ValueOf,
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (XmlQualifiedName, "<init>", "(Ljava/lang/String;)V") => Self::Construct(1),
        (XmlQualifiedName, "<init>", "(Ljava/lang/String;Ljava/lang/String;)V") => Self::Construct(2),
        (XmlQualifiedName, "<init>", "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V") => Self::Construct(3),
        (XmlQualifiedName, "getNamespaceURI", STRING) => Self::Get(URI),
        (XmlQualifiedName, "getLocalPart", STRING) => Self::Get(LOCAL),
        (XmlQualifiedName, "getPrefix", STRING) => Self::Get(PREFIX),
        (XmlQualifiedName, "equals", EQUALS) => Self::Equals,
        (XmlQualifiedName, "hashCode", "()I") => Self::Hash,
        (XmlQualifiedName, "toString", STRING) => Self::Display,
        (XmlQualifiedName, "valueOf", VALUE_OF) => Self::ValueOf,
    }

    pub(super) fn flags(self) -> u16 {
        match self {
            Self::ValueOf => PUBLIC | STATIC,
            Self::Equals | Self::Hash => PUBLIC | FINAL,
            _ => PUBLIC,
        }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        match self {
            Self::Construct(arguments) => {
                let local = if arguments == 1 { 1 } else { 2 };
                nonnull_with(local, Builtin::IllegalArgumentException, linker, code);
                if arguments == 3 {
                    nonnull_with(3, Builtin::IllegalArgumentException, linker, code);
                }
                code.extend([W::LocalGet(0), cast(class)]);
                if arguments == 1 {
                    code.push(empty(linker));
                } else {
                    code.push(W::LocalGet(1));
                    empty_if_null(1, linker, code);
                }
                code.push(set(class, URI));
                code.extend([
                    W::LocalGet(0),
                    cast(class),
                    W::LocalGet(local),
                    set(class, LOCAL),
                ]);
                let prefix = if arguments == 3 {
                    W::LocalGet(3)
                } else {
                    empty(linker)
                };
                code.extend([W::LocalGet(0), cast(class), prefix, set(class, PREFIX)]);
            }
            Self::Get(slot) => field(class, slot, 0, code),
            Self::Equals => {
                code.extend([
                    W::LocalGet(1),
                    W::RefTestNonNull(HeapType::Concrete(class)),
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                    W::I32Const(0),
                    W::Return,
                    W::End,
                ]);
                let equals = linker.string_equals();
                for slot in [URI, LOCAL] {
                    field(class, slot, 0, code);
                    field(class, slot, 1, code);
                    code.push(W::Call(equals));
                }
                code.push(W::I32And);
            }
            Self::Hash => {
                let hash = virtual_call(Builtin::String, "hashCode", "()I", linker)?;
                for slot in [URI, LOCAL] {
                    field(class, slot, 0, code);
                    code.push(W::Call(hash));
                }
                code.push(W::I32Xor);
            }
            Self::Display => {
                field(class, URI, 0, code);
                code.extend([
                    W::Call(virtual_call(Builtin::String, "isEmpty", "()Z", linker)?),
                    W::If(BlockType::Result(PAYLOAD)),
                ]);
                field(class, LOCAL, 0, code);
                code.extend([W::Else, W::Call(concat::word("{", linker))]);
                field(class, URI, 0, code);
                code.push(W::Call(concat::word("}", linker)));
                field(class, LOCAL, 0, code);
                code.extend([W::Call(linker.concatenate_strings(4)), W::End]);
            }
            Self::ValueOf => return value_of(linker, code),
        }
        Ok(Vec::new())
    }
}

fn value_of<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    // Both paths allocate directly without invoking a constructor. Retain
    // virtual targets even when valueOf is the only QName allocation site.
    let class = instance(XmlQualifiedName, linker);
    nonnull_with(0, Builtin::IllegalArgumentException, linker, code);
    let starts = virtual_call(
        Builtin::String,
        "startsWith",
        "(Ljava/lang/String;)Z",
        linker,
    )?;
    code.extend([
        W::LocalGet(0),
        W::Call(concat::word("{", linker)),
        W::Call(starts),
        W::I32Eqz,
        W::If(BlockType::Empty),
        empty(linker),
        W::LocalGet(0),
        empty(linker),
        W::StructNew(class),
        W::Return,
        W::End,
        W::LocalGet(0),
        W::I32Const('}' as i32),
        W::Call(virtual_call(Builtin::String, "indexOf", "(I)I", linker)?),
        W::LocalTee(1),
        W::I32Const(2),
        W::I32LtS,
        W::If(BlockType::Empty),
    ]);
    throw(Builtin::IllegalArgumentException, linker, code);
    code.extend([
        W::End,
        W::LocalGet(0),
        W::I32Const(1),
        W::LocalGet(1),
        W::Call(virtual_call(
            Builtin::String,
            "substring",
            "(II)Ljava/lang/String;",
            linker,
        )?),
        W::LocalGet(0),
        W::LocalGet(1),
        W::I32Const(1),
        W::I32Add,
        W::Call(virtual_call(
            Builtin::String,
            "substring",
            "(I)Ljava/lang/String;",
            linker,
        )?),
        empty(linker),
        W::StructNew(class),
    ]);
    Ok(vec![ValType::I32])
}

pub(super) fn empty<R: Read + Seek>(linker: &mut Linker<R>) -> W<'static> {
    W::Call(concat::word("", linker))
}

pub(super) fn empty_if_null<R: Read + Seek>(
    local: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.extend([
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        empty(linker),
        W::Else,
        W::LocalGet(local),
        W::End,
    ]);
}

fn set(class: u32, slot: u32) -> W<'static> {
    W::StructSet {
        struct_type_index: class,
        field_index: slot,
    }
}
