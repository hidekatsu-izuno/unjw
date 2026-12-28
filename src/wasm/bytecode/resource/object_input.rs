//! ObjectInputStream framing over a guest block stream and DataInputStream.

pub(in crate::wasm::bytecode) mod block;
pub(in crate::wasm::bytecode) mod graph;

mod validation;

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, HeapType, Instruction as W, ValType};

use crate::java::classfile::{FINAL, MethodRef, PROTECTED, PUBLIC};
use crate::wasm::bytecode::{
    Body, concat,
    documents::{self, field, nonnull, virtual_call},
    exceptions::{self, Builtin, PAYLOAD, io},
    link::{Linker, NULL_REF},
};

pub(in crate::wasm::bytecode) const FIELDS: &[ValType] = &[
    PAYLOAD,
    PAYLOAD,
    ValType::I32,
    PAYLOAD,
    ValType::I32,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    ValType::I32,
    ValType::I64,
    ValType::I64,
    ValType::I32,
    PAYLOAD,
    PAYLOAD, // incomplete object frames (graph::pending)
];
pub(super) const FILTER: u32 = 7;
const FILTER_SET: u32 = 8;
const DEPTH: u32 = 9;
const REFERENCES: u32 = 10;
pub(in crate::wasm::bytecode) const OBJECT_INPUT: Builtin =
    Builtin::Document(documents::Class::ObjectInput);
const STREAM: Builtin = Builtin::ObjectInputStream;
const INPUT: Builtin = Builtin::InputStream;
const BLOCK: Builtin = Builtin::ObjectBlockInputStream;
const DATA: Builtin = Builtin::DataInputStream;
const CORRUPTED: Builtin = Builtin::IoException(io::Class::StreamCorrupted);
const OPTIONAL: Builtin = Builtin::IoException(io::Class::OptionalData);
const FRAMING: u32 = 0;
const PRIMITIVES: u32 = 1;
const OVERRIDE: u32 = 2;
const ACTIVE_DESC: u32 = 5;
const ACTIVE_OBJECT: u32 = 6;
pub(in crate::wasm::bytecode) const SUBSTITUTION_ENABLED: u32 = 11;
const SUBSTITUTE: &str = "(Ljava/lang/Object;)Ljava/lang/Object;";
const INITIALIZE: &str = "(Ljava/io/InputStream;)V";
const VOID: &str = "()V";
const OBJECT: &str = "()Ljava/lang/Object;";
const SINGLE: &str = "()I";
const RANGE: &str = "([BII)I";
const FULLY: &str = "([BII)V";
const RESOLVE_PROXY_CLASS: &str = "([Ljava/lang/String;)Ljava/lang/Class;";
const READ_DESCRIPTOR: &str = "()Ljava/io/ObjectStreamClass;";
const RESOLVE_CLASS: &str = "(Ljava/io/ObjectStreamClass;)Ljava/lang/Class;";
const HEADER: &str = "readStreamHeader";
const OVERRIDE_METHOD: &str = "readObjectOverride";

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    GetFilter,
    SetFilter,
    RegisterValidation,
    Init(bool),
    Header,
    ReadDescriptor,
    ResolveClass,
    ResolveProxyClass,
    EnableSubstitution,
    Substitute,
    Object {
        shared: bool,
    },
    Override,
    DefaultFields,
    ReadFields,
    Primitive {
        name: &'static str,
        signature: &'static str,
        arguments: u32,
    },
    Close,
}

impl Method {
    const METHODS: &[(&str, &str, Self)] = &[
        (
            "getObjectInputFilter",
            "()Ljava/io/ObjectInputFilter;",
            Self::GetFilter,
        ),
        (
            "setObjectInputFilter",
            "(Ljava/io/ObjectInputFilter;)V",
            Self::SetFilter,
        ),
        ("<init>", INITIALIZE, Self::Init(false)),
        ("enableResolveObject", "(Z)Z", Self::EnableSubstitution),
        ("resolveObject", SUBSTITUTE, Self::Substitute),
        ("<init>", VOID, Self::Init(true)),
        (HEADER, VOID, Self::Header),
        ("readClassDescriptor", READ_DESCRIPTOR, Self::ReadDescriptor),
        ("resolveClass", RESOLVE_CLASS, Self::ResolveClass),
        (
            "resolveProxyClass",
            RESOLVE_PROXY_CLASS,
            Self::ResolveProxyClass,
        ),
        ("readObject", OBJECT, Self::Object { shared: true }),
        ("readUnshared", OBJECT, Self::Object { shared: false }),
        (OVERRIDE_METHOD, OBJECT, Self::Override),
        ("defaultReadObject", VOID, Self::DefaultFields),
        (
            "registerValidation",
            "(Ljava/io/ObjectInputValidation;I)V",
            Self::RegisterValidation,
        ),
        (
            "readFields",
            "()Ljava/io/ObjectInputStream$GetField;",
            Self::ReadFields,
        ),
        ("close", VOID, Self::Close),
    ];

    const PRIMITIVE: &[(&str, &str, u32)] = &[
        ("read", SINGLE, 0),
        ("read", RANGE, 3),
        ("available", SINGLE, 0),
        ("skipBytes", "(I)I", 1),
        ("readFully", "([B)V", 1),
        ("readFully", FULLY, 3),
        ("readBoolean", "()Z", 0),
        ("readByte", "()B", 0),
        ("readUnsignedByte", SINGLE, 0),
        ("readShort", "()S", 0),
        ("readUnsignedShort", SINGLE, 0),
        ("readChar", "()C", 0),
        ("readInt", SINGLE, 0),
        ("readLong", "()J", 0),
        ("readFloat", "()F", 0),
        ("readDouble", "()D", 0),
        ("readLine", "()Ljava/lang/String;", 0),
        ("readUTF", "()Ljava/lang/String;", 0),
    ];

    pub fn find(name: &str, descriptor: &str) -> Option<Self> {
        Self::METHODS
            .iter()
            .find_map(|&(n, d, method)| ((n, d) == (name, descriptor)).then_some(method))
            .or_else(|| {
                Self::PRIMITIVE.iter().find_map(|&(n, d, arguments)| {
                    ((n, d) == (name, descriptor)).then_some(Self::Primitive {
                        name: n,
                        signature: d,
                        arguments,
                    })
                })
            })
    }

    pub fn signatures() -> impl Iterator<Item = (&'static str, &'static str)> {
        Self::METHODS
            .iter()
            .map(|&(n, d, _)| (n, d))
            .chain(Self::PRIMITIVE.iter().map(|&(n, d, _)| (n, d)))
    }

    pub fn flags(self) -> u16 {
        match self {
            Self::EnableSubstitution | Self::Substitute => PROTECTED,
            Self::Init(true)
            | Self::Header
            | Self::Override
            | Self::ReadDescriptor
            | Self::ResolveClass
            | Self::ResolveProxyClass => PROTECTED,
            Self::GetFilter | Self::SetFilter | Self::Object { shared: true } => PUBLIC | FINAL,
            _ => PUBLIC,
        }
    }

    pub fn checked(self) -> &'static [&'static str] {
        match self {
            Self::GetFilter | Self::SetFilter | Self::EnableSubstitution => &[],
            Self::RegisterValidation => &[
                "java/io/NotActiveException",
                "java/io/InvalidObjectException",
            ],
            Self::Header => &["java/io/IOException", "java/io/StreamCorruptedException"],
            Self::Object { .. }
            | Self::Override
            | Self::ReadDescriptor
            | Self::ResolveClass
            | Self::ResolveProxyClass
            | Self::DefaultFields
            | Self::ReadFields => &["java/io/IOException", "java/lang/ClassNotFoundException"],
            _ => &["java/io/IOException"],
        }
    }

    pub fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        if matches!(self, Self::Init(_)) && linker.classes.target_release() >= 9 {
            let get = super::serialization::get_serial_filter(class, linker)?;
            if linker.classes.target_release() >= 17 {
                let temp = if matches!(self, Self::Init(true)) {
                    1
                } else {
                    2
                };
                let mut value = Vec::new();
                super::serialization::filter_factory::apply(
                    class,
                    Some(get),
                    temp,
                    linker,
                    &mut value,
                )?;
                put(class, FILTER, 0, value, &mut code);
            } else {
                put(class, FILTER, 0, [W::Call(get)], &mut code);
            }
        }
        let locals = match self {
            Self::RegisterValidation => validation::register(class, linker, &mut code),
            Self::EnableSubstitution => {
                field(class, SUBSTITUTION_ENABLED, 0, &mut code);
                put(class, SUBSTITUTION_ENABLED, 0, [W::LocalGet(1)], &mut code);
                vec![]
            }
            Self::Substitute => {
                code.push(W::LocalGet(1));
                vec![]
            }
            Self::GetFilter => {
                field(class, FILTER, 0, &mut code);
                vec![]
            }
            Self::SetFilter => {
                field(class, REFERENCES, 0, &mut code);
                code.extend([W::I64Eqz, W::I32Eqz, W::If(BlockType::Empty)]);
                fail(
                    Builtin::IllegalStateException,
                    "filter can not be set after an object has been read",
                    linker,
                    &mut code,
                );
                code.push(W::End);
                field(class, FILTER_SET, 0, &mut code);
                code.push(W::If(BlockType::Empty));
                fail(
                    Builtin::IllegalStateException,
                    "filter can not be set more than once",
                    linker,
                    &mut code,
                );
                code.push(W::End);
                put(class, FILTER_SET, 0, [W::I32Const(1)], &mut code);
                if linker.classes.target_release() >= 17 {
                    super::serialization::filter_factory::apply(class, None, 1, linker, &mut code)?;
                    code.push(W::LocalSet(1));
                    field(class, FILTER, 0, &mut code);
                    code.extend([
                        W::RefIsNull,
                        W::I32Eqz,
                        W::LocalGet(1),
                        W::RefIsNull,
                        W::I32And,
                        W::If(BlockType::Empty),
                    ]);
                    fail(
                        Builtin::IllegalStateException,
                        "filter can not be replaced with null filter",
                        linker,
                        &mut code,
                    );
                    code.push(W::End);
                }
                put(class, FILTER, 0, [W::LocalGet(1)], &mut code);
                vec![]
            }
            Self::Init(false) => initialize(class, linker, &mut code)?,
            Self::Init(true) => {
                put(class, OVERRIDE, 0, [W::I32Const(1)], &mut code);
                vec![PAYLOAD]
            }
            Self::ReadDescriptor => graph::read_descriptor(class, linker, &mut code)?,
            Self::ResolveClass => graph::resolve_class(linker, &mut code)?,
            Self::ResolveProxyClass => graph::proxy::resolve(class, linker, &mut code)?,
            Self::Header => read_header(class, linker, &mut code)?,
            Self::Object { shared } => read_object(class, shared, linker, &mut code)?,
            Self::DefaultFields | Self::ReadFields => graph::callback::read_fields(
                class,
                matches!(self, Self::ReadFields),
                linker,
                &mut code,
            )?,
            Self::Override => {
                code.push(null());
                vec![]
            }
            Self::Primitive {
                name,
                signature,
                arguments,
            } => primitive(class, name, signature, arguments, linker, &mut code)?,
            Self::Close => {
                field(class, FRAMING, 0, &mut code);
                code.push(W::Call(block_call(class, "close", VOID, linker)?));
                vec![]
            }
        };
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}

fn initialize<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let block = linker.builtin_instance(BLOCK);
    let data = linker.builtin_instance(DATA);
    let bytes = linker.classes.load("[B")?;
    block::allocate(block, bytes, code);
    code.push(W::LocalSet(2));
    put(class, FRAMING, 0, [W::LocalGet(2)], code);
    let init = linker
        .construct(
            class,
            &MethodRef {
                class: DATA.name().into(),
                name: "<init>".into(),
                descriptor: INITIALIZE.into(),
            },
            data,
            data,
        )?
        .expect("DataInputStream has an input constructor");
    code.extend([
        W::StructNewDefault(data),
        W::LocalTee(3),
        W::LocalGet(2),
        W::Call(init),
    ]);
    put(class, PRIMITIVES, 0, [W::LocalGet(3)], code);
    code.extend([
        W::LocalGet(0),
        W::Call(protected(class, HEADER, VOID, linker)?),
    ]);
    block::resume(block, 2, code);
    Ok(vec![PAYLOAD; 2])
}

fn read_header<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let primitive = block_call(class, "readRawScalar", "(I)J", linker)?;
    for local in [1, 2] {
        field(class, FRAMING, 0, code);
        code.extend([
            W::I32Const(2),
            W::Call(primitive),
            W::I32WrapI64,
            W::LocalSet(local),
        ]);
    }
    code.extend([
        W::LocalGet(1),
        W::I32Const(0xaced),
        W::I32Ne,
        W::LocalGet(2),
        W::I32Const(5),
        W::I32Ne,
        W::I32Or,
        W::If(BlockType::Empty),
    ]);
    hex_error(
        "invalid stream header: ",
        &[(1, 4), (2, 4)],
        3,
        linker,
        code,
    )?;
    code.push(W::End);
    Ok(vec![ValType::I32, ValType::I32, PAYLOAD])
}

fn primitive<R: Read + Seek>(
    class: u32,
    name: &str,
    signature: &str,
    arguments: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    if name == "read" && arguments != 1 || name == "available" {
        if arguments == 3 {
            check_range(class, linker, code)?;
        }
        field(class, FRAMING, 0, code);
        code.extend((1..=arguments).map(W::LocalGet));
        code.push(W::Call(block_call(class, name, signature, linker)?));
        return Ok(vec![]);
    }
    if name == "readFully" && arguments == 3 {
        check_range(class, linker, code)?;
    }
    let width = match name {
        "readShort" | "readUnsignedShort" | "readChar" => 2,
        "readInt" | "readFloat" => 4,
        "readLong" | "readDouble" => 8,
        _ => 0,
    };
    if width != 0 {
        let block = linker.classes.load_builtin(BLOCK);
        field(class, FRAMING, 0, code);
        code.push(W::LocalSet(1));
        nonnull(1, linker, code);
        field(block, block::MODE, 1, code);
        code.extend([
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::LocalGet(1),
            W::I32Const(width),
            W::Call(block_call(class, "readRawScalar", "(I)J", linker)?),
        ]);
        if width != 8 {
            code.push(W::I32WrapI64);
        }
        match name {
            "readShort" => code.push(W::I32Extend16S),
            "readFloat" => code.push(W::F32ReinterpretI32),
            "readDouble" => code.push(W::F64ReinterpretI64),
            _ => {}
        }
        code.extend([W::Return, W::End]);
    }
    field(class, PRIMITIVES, 0, code);
    code.extend((1..=arguments).map(W::LocalGet));
    code.push(W::Call(virtual_call(DATA, name, signature, linker)?));
    Ok(if width == 0 { vec![] } else { vec![PAYLOAD] })
}

fn check_range<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let bytes = linker.classes.load("[B")?;
    nonnull(1, linker, code);
    if linker.classes.target_release() == 8 {
        code.extend([
            W::LocalGet(2),
            W::I32Const(0),
            W::I32LtS,
            W::LocalGet(3),
            W::I32Const(0),
            W::I32LtS,
            W::I32Or,
            W::LocalGet(3),
            W::LocalGet(1),
            cast(bytes),
            W::ArrayLen,
            W::LocalGet(2),
            W::I32Sub,
            W::I32GtS,
            W::I32Or,
            W::If(BlockType::Empty),
        ]);
        raise(Builtin::IndexOutOfBoundsException, linker, code);
        code.push(W::End);
    } else {
        let check = linker.call(
            class,
            &MethodRef {
                class: Builtin::Objects.name().into(),
                name: "checkFromIndexSize".into(),
                descriptor: "(III)I".into(),
            },
            false,
        )?;
        code.extend([
            W::LocalGet(2),
            W::LocalGet(3),
            W::LocalGet(1),
            cast(bytes),
            W::ArrayLen,
            W::Call(check),
            W::Drop,
        ]);
    }
    Ok(())
}

fn read_object<R: Read + Seek>(
    class: u32,
    shared: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let (input, token, remaining, failure, message, mode) = (1, 2, 3, 4, 5, 6);
    if shared {
        field(class, OVERRIDE, 0, code);
        code.extend([
            W::If(BlockType::Empty),
            W::LocalGet(0),
            W::Call(protected(class, OVERRIDE_METHOD, OBJECT, linker)?),
            W::Return,
            W::End,
        ]);
    }
    let block = linker.classes.load_builtin(BLOCK);
    field(class, FRAMING, 0, code);
    code.push(W::LocalSet(input));
    nonnull(input, linker, code);
    field(block, block::DEFAULT_DATA_END, input, code);
    code.push(W::If(BlockType::Empty));
    optional(true, remaining, failure, linker, code);
    code.push(W::End);
    block::remaining(block, input, code);
    code.extend([
        W::LocalTee(remaining),
        W::I32Const(0),
        W::I32GtS,
        W::If(BlockType::Empty),
    ]);
    optional(false, remaining, failure, linker, code);
    code.push(W::End);
    code.push(W::Loop(BlockType::Empty));
    code.extend([
        W::LocalGet(input),
        W::Call(block_call(class, "peekRaw", SINGLE, linker)?),
        W::LocalTee(token),
        W::I32Const(0x79),
        W::I32Eq,
        W::If(BlockType::Empty),
    ]);
    block::consume_peek(block, input, code);
    graph::reset(class, code);
    code.extend([W::Br(1), W::End, W::End]);
    code.extend([
        W::LocalGet(token),
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Empty),
    ]);
    raise(Builtin::EOFException, linker, code);
    code.extend([
        W::End,
        W::LocalGet(token),
        W::I32Const(0x70),
        W::I32Eq,
        W::If(BlockType::Empty),
    ]);
    block::consume_peek(block, input, code);
    field(block, block::MODE, input, code);
    code.push(W::If(BlockType::Empty));
    block::resume(block, input, code);
    code.push(W::End);
    code.extend([null(), W::Return, W::End]);
    code.extend([
        W::LocalGet(token),
        W::I32Const(0x78),
        W::I32Eq,
        W::If(BlockType::Empty),
    ]);
    require_block_mode(block, input, "unexpected end of block data", linker, code);
    optional(true, remaining, failure, linker, code);
    code.extend([
        W::End,
        W::LocalGet(token),
        W::I32Const(0x77),
        W::I32Eq,
        W::LocalGet(token),
        W::I32Const(0x7a),
        W::I32Eq,
        W::I32Or,
        W::If(BlockType::Empty),
    ]);
    require_block_mode(block, input, "unexpected block data", linker, code);
    block::resume(block, input, code);
    code.extend([
        W::LocalGet(input),
        W::Call(block_call(class, "ready", "()Z", linker)?),
        W::Drop,
    ]);
    block::remaining(block, input, code);
    code.push(W::LocalSet(remaining));
    optional(false, remaining, failure, linker, code);
    code.extend([
        W::End,
        W::LocalGet(token),
        W::I32Const(0x70),
        W::I32LtU,
        W::LocalGet(token),
        W::I32Const(0x7e),
        W::I32GtU,
        W::I32Or,
        W::If(BlockType::Empty),
    ]);
    hex_error("invalid type code: ", &[(token, 2)], message, linker, code)?;
    code.push(W::End);
    graph::start(input, block, mode, message, failure, shared, linker, code)?;
    Ok(vec![
        PAYLOAD,
        ValType::I32,
        ValType::I32,
        PAYLOAD,
        PAYLOAD,
        ValType::I32,
    ])
}

fn optional<R: Read + Seek>(
    eof: bool,
    remaining: u32,
    scratch: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let error = linker.exception(OPTIONAL);
    code.extend([W::StructNewDefault(error), W::LocalSet(scratch)]);
    put(
        error,
        io::OPTIONAL_LENGTH,
        scratch,
        [if eof {
            W::I32Const(0)
        } else {
            W::LocalGet(remaining)
        }],
        code,
    );
    put(
        error,
        io::OPTIONAL_EOF,
        scratch,
        [W::I32Const(i32::from(eof))],
        code,
    );
    code.extend([W::LocalGet(scratch), W::Throw(exceptions::TAG)]);
}

fn require_block_mode<R: Read + Seek>(
    block: u32,
    input: u32,
    message: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    field(block, block::MODE, input, code);
    code.extend([W::I32Eqz, W::If(BlockType::Empty)]);
    fail(CORRUPTED, message, linker, code);
    code.push(W::End);
}

fn protected<R: Read + Seek>(
    class: u32,
    name: &str,
    descriptor: &str,
    linker: &mut Linker<R>,
) -> Result<u32> {
    let target = MethodRef {
        class: STREAM.name().into(),
        name: name.into(),
        descriptor: descriptor.into(),
    };
    Ok(linker.virtual_call(class, &target, false)?.0)
}

fn block_call<R: Read + Seek>(
    class: u32,
    name: &str,
    descriptor: &str,
    linker: &mut Linker<R>,
) -> Result<u32> {
    let target = MethodRef {
        class: BLOCK.name().into(),
        name: name.into(),
        descriptor: descriptor.into(),
    };
    Ok(linker.virtual_call(class, &target, false)?.0)
}

fn hex_error<R: Read + Seek>(
    prefix: &str,
    values: &[(u32, usize)],
    scratch: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let size = prefix.len() + values.iter().map(|(_, width)| width).sum::<usize>();
    let chars = linker.classes.load("[C")?;
    code.extend([
        W::I32Const(size as i32),
        W::ArrayNewDefault(chars),
        W::LocalSet(scratch),
    ]);
    let mut offset = 0;
    for unit in prefix.bytes() {
        code.extend([
            W::LocalGet(scratch),
            cast(chars),
            W::I32Const(offset),
            W::I32Const(i32::from(unit)),
            W::ArraySet(chars),
        ]);
        offset += 1;
    }
    for &(local, width) in values {
        for shift in (0..width).rev() {
            code.extend([
                W::LocalGet(scratch),
                cast(chars),
                W::I32Const(offset),
                W::LocalGet(local),
                W::I32Const((shift * 4) as i32),
                W::I32ShrU,
                W::I32Const(15),
                W::I32And,
                W::I32Const(48),
                W::I32Add,
                W::LocalGet(local),
                W::I32Const((shift * 4) as i32),
                W::I32ShrU,
                W::I32Const(15),
                W::I32And,
                W::I32Const(10),
                W::I32GeU,
                W::I32Const(i32::from(b'A' - b'0' - 10)),
                W::I32Mul,
                W::I32Add,
                W::ArraySet(chars),
            ]);
            offset += 1;
        }
    }
    code.extend([
        W::LocalGet(scratch),
        W::StructNew(linker.runtime_string()),
        W::LocalSet(scratch),
    ]);
    exceptions::throw_new_with_message(linker.exception(CORRUPTED), W::LocalGet(scratch), code);
    Ok(())
}

fn put(
    class: u32,
    member: u32,
    receiver: u32,
    value: impl IntoIterator<Item = W<'static>>,
    code: &mut Vec<W<'static>>,
) {
    code.extend([W::LocalGet(receiver), cast(class)]);
    code.extend(value);
    code.push(W::StructSet {
        struct_type_index: class,
        field_index: member,
    });
}
fn cast(class: u32) -> W<'static> {
    W::RefCastNonNull(HeapType::Concrete(class))
}
fn null() -> W<'static> {
    W::RefNull(NULL_REF)
}
fn raise<R: Read + Seek>(class: Builtin, linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    code.extend(exceptions::throw_new(linker.exception(class)));
}
fn fail<R: Read + Seek>(
    class: Builtin,
    message: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let message = concat::word(message, linker);
    if class == Builtin::IoException(exceptions::io::Class::InvalidClass) {
        exceptions::throw_with_field(
            linker.exception(class),
            null(),
            W::Call(message),
            |c| c.push(null()),
            code,
        );
    } else {
        exceptions::throw_new_with_message(linker.exception(class), W::Call(message), code);
    }
}
