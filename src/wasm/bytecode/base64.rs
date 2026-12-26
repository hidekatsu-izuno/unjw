//! java.util.Base64 array, String and ByteBuffer conversions.

mod stream;

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, HeapType, Instruction as W, ValType};

use crate::{
    java::classfile::{FINAL, MethodRef, PUBLIC, STATIC},
    wasm::archive_runtime::{Import, base64 as abi},
};

use super::{
    Body, Value,
    arrays::ARRAY_HEAP,
    concat, documents,
    exceptions::{self, Builtin, PAYLOAD},
    link::Linker,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Class {
    Base64,
    Encoder,
    Decoder,
    EncOutputStream,
    DecInputStream,
}

use Class::*;

impl Class {
    pub const ALL: &[Self] = &[Base64, Encoder, Decoder, EncOutputStream, DecInputStream];

    pub fn name(self) -> &'static str {
        match self {
            Base64 => "java/util/Base64",
            Encoder => "java/util/Base64$Encoder",
            Decoder => "java/util/Base64$Decoder",
            EncOutputStream => "java/util/Base64$EncOutputStream",
            DecInputStream => "java/util/Base64$DecInputStream",
        }
    }

    pub fn access(self) -> u16 {
        match self {
            EncOutputStream | DecInputStream => 0,
            _ => PUBLIC | FINAL,
        }
    }

    pub fn parent(self) -> Builtin {
        match self {
            EncOutputStream => Builtin::FilterOutputStream,
            DecInputStream => Builtin::InputStream,
            _ => Builtin::Object,
        }
    }

    pub fn fields(self) -> &'static [ValType] {
        match self {
            Base64 => &[],
            Encoder => &[ValType::I32, ValType::I32, ValType::I32, PAYLOAD],
            Decoder => &[ValType::I32],
            EncOutputStream => stream::OUTPUT_FIELDS,
            DecInputStream => stream::INPUT_FIELDS,
        }
    }
}

const DIALECT: u32 = 0;
const PADDING: u32 = 1;
const WIDTH: u32 = 2;
const NEWLINE: u32 = 3;
const ENCODER: &str = "()Ljava/util/Base64$Encoder;";
const DECODER: &str = "()Ljava/util/Base64$Decoder;";
const BUFFER: &str = "java/nio/Buffer";
const BYTE_BUFFER: &str = "java/nio/ByteBuffer";
const BYTE_BUFFER_TYPE: &str = "()Ljava/nio/ByteBuffer;";

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Form {
    Array,
    Into,
    Buffer,
    String,
}

#[derive(Clone, Copy)]
pub(super) enum Method {
    Factory(Class, i32),
    Mime,
    WithoutPadding,
    Convert(Form),
    Stream(stream::Method),
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (Base64, "getEncoder", ENCODER) => Self::Factory(Encoder, abi::BASIC),
        (Base64, "getUrlEncoder", ENCODER) => Self::Factory(Encoder, abi::URL),
        (Base64, "getMimeEncoder", ENCODER) => Self::Factory(Encoder, abi::MIME),
        (Base64, "getMimeEncoder", "(I[B)Ljava/util/Base64$Encoder;") => Self::Mime,
        (Base64, "getDecoder", DECODER) => Self::Factory(Decoder, abi::BASIC),
        (Base64, "getUrlDecoder", DECODER) => Self::Factory(Decoder, abi::URL),
        (Base64, "getMimeDecoder", DECODER) => Self::Factory(Decoder, abi::MIME),
        (Encoder, "withoutPadding", ENCODER) => Self::WithoutPadding,
        (Encoder, "encode", "([B)[B") => Self::Convert(Form::Array),
        (Decoder, "decode", "([B)[B") => Self::Convert(Form::Array),
        (Encoder, "encode", "([B[B)I") => Self::Convert(Form::Into),
        (Decoder, "decode", "([B[B)I") => Self::Convert(Form::Into),
        (Encoder, "encode", "(Ljava/nio/ByteBuffer;)Ljava/nio/ByteBuffer;") => Self::Convert(Form::Buffer),
        (Decoder, "decode", "(Ljava/nio/ByteBuffer;)Ljava/nio/ByteBuffer;") => Self::Convert(Form::Buffer),
        (Encoder, "encodeToString", "([B)Ljava/lang/String;") => Self::Convert(Form::String),
        (Decoder, "decode", "(Ljava/lang/String;)[B") => Self::Convert(Form::String),
        (Encoder, "wrap", "(Ljava/io/OutputStream;)Ljava/io/OutputStream;") => Self::Stream(stream::Method::WrapOutput),
        (Decoder, "wrap", "(Ljava/io/InputStream;)Ljava/io/InputStream;") => Self::Stream(stream::Method::WrapInput),
        (EncOutputStream, "write", "(I)V") => Self::Stream(stream::Method::Write(true)),
        (EncOutputStream, "write", "([BII)V") => Self::Stream(stream::Method::Write(false)),
        (EncOutputStream, "flush", "()V") => Self::Stream(stream::Method::Flush),
        (EncOutputStream, "close", "()V") => Self::Stream(stream::Method::CloseOutput),
        (DecInputStream, "read", "()I") => Self::Stream(stream::Method::Read(true)),
        (DecInputStream, "read", "([BII)I") => Self::Stream(stream::Method::Read(false)),
        (DecInputStream, "available", "()I") => Self::Stream(stream::Method::Available),
        (DecInputStream, "close", "()V") => Self::Stream(stream::Method::CloseInput),
    }

    pub fn access(self) -> u16 {
        PUBLIC
            | if matches!(self, Self::Factory(..) | Self::Mime) {
                STATIC
            } else {
                0
            }
    }

    pub fn emit<R: Read + Seek>(
        self,
        class: u32,
        owner: Class,
        linker: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        let locals = match self {
            Self::Factory(result, dialect) => {
                factory(result, dialect, linker, &mut code)?;
                Vec::new()
            }
            Self::Mime => mime(class, linker, &mut code)?,
            Self::WithoutPadding => {
                code.extend(field(class, PADDING));
                code.extend([
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                    W::LocalGet(0),
                    W::Return,
                    W::End,
                ]);
                code.extend(field(class, DIALECT));
                code.push(W::I32Const(0));
                code.extend(field(class, WIDTH));
                code.extend(field(class, NEWLINE));
                code.push(W::StructNew(class));
                Vec::new()
            }
            Self::Convert(form) => convert(class, owner == Decoder, form, linker, &mut code)?,
            Self::Stream(method) => method.emit(class, linker, &mut code)?,
        };
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}

fn factory<R: Read + Seek>(
    result: Class,
    dialect: i32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let class = linker.builtin_instance(Builtin::Base64(result));
    let instance = linker.builtin_global(
        &format!("{}/dialect/{dialect}", result.name()),
        Value::Ref(class),
    );
    code.extend([
        W::GlobalGet(instance),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::I32Const(dialect),
    ]);
    if result == Encoder {
        code.push(W::I32Const(1));
        if dialect == abi::MIME {
            let bytes = linker.classes.load("[B")?;
            code.extend([
                W::I32Const(76),
                W::I32Const(13),
                W::I32Const(10),
                W::ArrayNewFixed {
                    array_type_index: bytes,
                    array_size: 2,
                },
            ]);
        } else {
            code.extend([W::I32Const(0), W::RefNull(ARRAY_HEAP)]);
        }
    }
    code.extend([
        W::StructNew(class),
        W::GlobalSet(instance),
        W::End,
        W::GlobalGet(instance),
    ]);
    Ok(())
}

fn mime<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let chars = linker.classes.load("[C")?;
    let bytes = linker.classes.load("[B")?;
    let encoder = linker.builtin_instance(Builtin::Base64(Encoder));
    nonnull(1, linker, code);
    code.extend([
        W::LocalGet(1),
        cast(bytes),
        empty(chars),
        W::Call(linker.import(Import::Base64Separator)),
        W::LocalTee(2),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    throw_message(2, Builtin::IllegalArgumentException, linker, code);
    code.extend([
        W::End,
        W::LocalGet(0),
        W::I32Const(-4),
        W::I32And,
        W::LocalTee(0),
        W::I32Const(0),
        W::I32LeS,
        W::If(BlockType::Empty),
        W::Call(linker.call(class, &method(Base64.name(), "getEncoder", ENCODER), false)?),
        W::Return,
        W::End,
        W::I32Const(abi::BASIC),
        W::I32Const(1),
        W::LocalGet(0),
        W::LocalGet(1),
        W::StructNew(encoder),
    ]);
    Ok(vec![PAYLOAD])
}

fn convert<R: Read + Seek>(
    class: u32,
    decoding: bool,
    form: Form,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let status = if form == Form::Into { 3 } else { 2 };
    let result = status + 1;
    let error = status + 2;
    let mut locals = vec![ValType::I32, PAYLOAD];
    if decoding {
        locals.push(PAYLOAD);
    }
    let buffer_bytes = status + locals.len() as u32;
    let bytes = linker.classes.load("[B")?;
    nonnull(1, linker, code);
    if form == Form::Into {
        nonnull(2, linker, code);
    }

    code.extend(field(class, DIALECT));
    if decoding {
        if form == Form::Buffer {
            buffer_base(class, linker, code)?;
        } else {
            code.push(W::I32Const(0));
        }
    } else {
        code.extend(field(class, PADDING));
        code.extend(field(class, WIDTH));
        code.extend(field(class, NEWLINE));
        code.push(W::RefCastNullable(HeapType::Concrete(bytes)));
    }

    match form {
        Form::Buffer => {
            buffer_input(class, result, buffer_bytes, bytes, linker, code)?;
            locals.push(PAYLOAD);
        }
        Form::String if decoding => {
            code.push(W::LocalGet(1));
            latin1(linker, code);
            code.push(W::Call(virtual_method(
                class,
                "java/lang/String",
                "getBytes",
                "(Ljava/nio/charset/Charset;)[B",
                linker,
            )?));
        }
        _ => code.push(W::LocalGet(1)),
    }
    code.push(cast(bytes));
    if form == Form::Into {
        code.extend([W::LocalGet(2), cast(bytes)]);
    } else {
        code.push(W::RefNull(ARRAY_HEAP));
    }
    if decoding {
        let chars = linker.classes.load("[C")?;
        code.extend([
            empty(chars),
            W::Call(linker.import(Import::Base64Decode)),
            W::LocalSet(error),
        ]);
    } else {
        code.push(W::Call(linker.import(Import::Base64Encode)));
    }
    code.extend([W::LocalSet(result), W::LocalSet(status)]);
    if decoding {
        code.extend([
            W::LocalGet(error),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
        ]);
        throw_message(error, Builtin::IllegalArgumentException, linker, code);
        code.push(W::End);
    }
    check_capacity(decoding, status, linker, code);

    match form {
        Form::Into => code.push(W::LocalGet(status)),
        Form::Buffer => buffer_output(class, result, linker, code)?,
        Form::String if !decoding => string_output(class, result, linker, code)?,
        _ => code.push(W::LocalGet(result)),
    }
    Ok(locals)
}

fn buffer_base<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let has_array = virtual_method(class, BYTE_BUFFER, "hasArray", "()Z", linker)?;
    let array_offset = virtual_method(class, BYTE_BUFFER, "arrayOffset", "()I", linker)?;
    let position = virtual_method(class, BUFFER, "position", "()I", linker)?;
    code.extend([
        W::LocalGet(1),
        W::Call(has_array),
        W::If(BlockType::Result(ValType::I32)),
        W::LocalGet(1),
        W::Call(array_offset),
        W::LocalGet(1),
        W::Call(position),
        W::I32Add,
        W::Else,
        W::I32Const(0),
        W::End,
    ]);
    Ok(())
}

fn buffer_input<R: Read + Seek>(
    class: u32,
    duplicate: u32,
    copy: u32,
    bytes: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let duplicate_method =
        virtual_method(class, BYTE_BUFFER, "duplicate", BYTE_BUFFER_TYPE, linker)?;
    let remaining = virtual_method(class, BUFFER, "remaining", "()I", linker)?;
    let get = virtual_method(
        class,
        BYTE_BUFFER,
        "get",
        "([B)Ljava/nio/ByteBuffer;",
        linker,
    )?;
    code.extend([
        W::LocalGet(1),
        W::Call(duplicate_method),
        W::LocalTee(duplicate),
        W::Call(remaining),
        W::ArrayNewDefault(bytes),
        W::LocalSet(copy),
        W::LocalGet(duplicate),
        W::LocalGet(copy),
        W::Call(get),
        W::Drop,
        W::LocalGet(copy),
    ]);
    Ok(())
}

fn buffer_output<R: Read + Seek>(
    class: u32,
    result: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let limit = virtual_method(class, BUFFER, "limit", "()I", linker)?;
    let position = virtual_method(class, BUFFER, "position", "(I)Ljava/nio/Buffer;", linker)?;
    let wrap = linker.call(
        class,
        &method(BYTE_BUFFER, "wrap", "([B)Ljava/nio/ByteBuffer;"),
        false,
    )?;
    code.extend([
        W::LocalGet(1),
        W::LocalGet(1),
        W::Call(limit),
        W::Call(position),
        W::Drop,
        W::LocalGet(result),
        W::Call(wrap),
    ]);
    Ok(())
}

fn string_output<R: Read + Seek>(
    class: u32,
    result: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let string = linker.runtime_string();
    let constructor = linker
        .construct(
            class,
            &method(
                "java/lang/String",
                "<init>",
                "([BLjava/nio/charset/Charset;)V",
            ),
            string,
            string,
        )?
        .expect("String charset constructor");
    code.extend([
        W::StructNewDefault(string),
        W::LocalTee(1),
        W::LocalGet(result),
    ]);
    latin1(linker, code);
    code.extend([W::Call(constructor), W::LocalGet(1)]);
    Ok(())
}

fn latin1<R: Read + Seek>(linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    let owner = Builtin::Document(documents::Class::StandardCharsets);
    let class = linker.classes.load_builtin(owner);
    code.extend([
        W::Call(linker.initialize(class)),
        W::GlobalGet(linker.object_constant(owner, "ISO_8859_1").index),
    ]);
}

fn check_capacity<R: Read + Seek>(
    decoding: bool,
    status: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.extend([
        W::LocalGet(status),
        W::I32Const(abi::TOO_SMALL),
        W::I32Eq,
        W::If(BlockType::Empty),
    ]);
    let message = if decoding {
        "Output byte array is too small for decoding all input bytes"
    } else {
        "Output byte array is too small for encoding all input bytes"
    };
    exceptions::throw_new_with_message(
        linker.exception(Builtin::IllegalArgumentException),
        W::Call(concat::word(message, linker)),
        code,
    );
    code.extend([
        W::End,
        W::LocalGet(status),
        W::I32Const(abi::OUT_OF_MEMORY),
        W::I32Eq,
        W::If(BlockType::Empty),
    ]);
    code.extend(exceptions::throw_new(
        linker.exception(Builtin::OutOfMemoryError),
    ));
    code.push(W::End);
}

fn throw_message<R: Read + Seek>(
    local: u32,
    class: Builtin,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.extend([
        W::LocalGet(local),
        W::StructNew(linker.runtime_string()),
        W::LocalSet(local),
    ]);
    exceptions::throw_new_with_message(linker.exception(class), W::LocalGet(local), code);
}

fn nonnull<R: Read + Seek>(local: u32, linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    code.push(W::LocalGet(local));
    exceptions::check_nonnull(code, local, linker.exception(Builtin::NullPointerException));
    code.push(W::Drop);
}

fn field(class: u32, field_index: u32) -> [W<'static>; 3] {
    [
        W::LocalGet(0),
        cast(class),
        W::StructGet {
            struct_type_index: class,
            field_index,
        },
    ]
}

fn cast(class: u32) -> W<'static> {
    W::RefCastNonNull(HeapType::Concrete(class))
}

fn empty(class: u32) -> W<'static> {
    W::ArrayNewFixed {
        array_type_index: class,
        array_size: 0,
    }
}

fn virtual_method<R: Read + Seek>(
    class: u32,
    owner: &str,
    name: &str,
    descriptor: &str,
    linker: &mut Linker<R>,
) -> Result<u32> {
    Ok(linker
        .virtual_call(class, &method(owner, name, descriptor), false)?
        .0)
}

fn method(class: &str, name: &str, descriptor: &str) -> MethodRef {
    MethodRef {
        class: class.into(),
        name: name.into(),
        descriptor: descriptor.into(),
    }
}
