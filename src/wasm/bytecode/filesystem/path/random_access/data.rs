//! DataInput and DataOutput on the live RandomAccessFile cursor.

use super::*;
use crate::java::classfile::MethodRef;
use crate::wasm::bytecode::resource::{
    data_input::{self, Scalar as ReadScalar},
    data_output::{self, Scalar as WriteScalar},
};

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Read(ReadScalar),
    Fully(bool),
    Line,
    ReadUtf,
    Write(WriteScalar),
    Text(bool),
    WriteUtf,
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (Class::Random(Kind::RandomFile), "readFully", "([B)V" | WRITE_RANGE) => Self::Fully(descriptor == WRITE_RANGE),
        (Class::Random(Kind::RandomFile), "readBoolean", "()Z") => Self::Read(ReadScalar::Boolean),
        (Class::Random(Kind::RandomFile), "readByte", "()B") => Self::Read(ReadScalar::Byte),
        (Class::Random(Kind::RandomFile), "readUnsignedByte", "()I") => Self::Read(ReadScalar::UnsignedByte),
        (Class::Random(Kind::RandomFile), "readShort", "()S") => Self::Read(ReadScalar::Short),
        (Class::Random(Kind::RandomFile), "readUnsignedShort", "()I") => Self::Read(ReadScalar::UnsignedShort),
        (Class::Random(Kind::RandomFile), "readChar", "()C") => Self::Read(ReadScalar::Char),
        (Class::Random(Kind::RandomFile), "readInt", "()I") => Self::Read(ReadScalar::Int),
        (Class::Random(Kind::RandomFile), "readLong", "()J") => Self::Read(ReadScalar::Long),
        (Class::Random(Kind::RandomFile), "readFloat", "()F") => Self::Read(ReadScalar::Float),
        (Class::Random(Kind::RandomFile), "readDouble", "()D") => Self::Read(ReadScalar::Double),
        (Class::Random(Kind::RandomFile), "readLine", "()Ljava/lang/String;") => Self::Line,
        (Class::Random(Kind::RandomFile), "readUTF", "()Ljava/lang/String;") => Self::ReadUtf,
        (Class::Random(Kind::RandomFile), "writeBoolean", "(Z)V") => Self::Write(WriteScalar::Boolean),
        (Class::Random(Kind::RandomFile), "writeByte", "(I)V") => Self::Write(WriteScalar::Byte),
        (Class::Random(Kind::RandomFile), "writeChar" | "writeShort", "(I)V") => Self::Write(WriteScalar::Short),
        (Class::Random(Kind::RandomFile), "writeInt", "(I)V") => Self::Write(WriteScalar::Int),
        (Class::Random(Kind::RandomFile), "writeLong", "(J)V") => Self::Write(WriteScalar::Long),
        (Class::Random(Kind::RandomFile), "writeFloat", "(F)V") => Self::Write(WriteScalar::Float),
        (Class::Random(Kind::RandomFile), "writeDouble", "(D)V") => Self::Write(WriteScalar::Double),
        (Class::Random(Kind::RandomFile), "writeBytes" | "writeChars", "(Ljava/lang/String;)V") => Self::Text(name == "writeChars"),
        (Class::Random(Kind::RandomFile), "writeUTF", "(Ljava/lang/String;)V") => Self::WriteUtf,
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        random: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        match self {
            Self::Read(kind @ (ReadScalar::Long | ReadScalar::Double))
                if linker.classes.target_release() < 21 =>
            {
                let read = virtual_call(RANDOM, "readInt", "()I", linker)?;
                code.extend([
                    W::LocalGet(0),
                    W::Call(read),
                    W::I64ExtendI32S,
                    W::I64Const(32),
                    W::I64Shl,
                    W::LocalGet(0),
                    W::Call(read),
                    W::I64ExtendI32U,
                    W::I64Or,
                ]);
                if matches!(kind, ReadScalar::Double) {
                    code.push(W::F64ReinterpretI64);
                }
                Ok(Vec::new())
            }
            Self::Read(kind) => {
                data_input::scalar(random, RANDOM, None, DATA_BYTES, kind, false, linker, code)
            }
            Self::Fully(range) => fully(range, linker, code),
            Self::Line => line(random, linker, code),
            Self::ReadUtf => {
                let read = linker.call(
                    random,
                    &MethodRef {
                        class: Builtin::DataInputStream.name().into(),
                        name: "readUTF".into(),
                        descriptor: "(Ljava/io/DataInput;)Ljava/lang/String;".into(),
                    },
                    false,
                )?;
                code.extend([W::LocalGet(0), W::Call(read)]);
                Ok(Vec::new())
            }
            Self::Write(kind) => scalar(random, kind, linker, code),
            Self::Text(chars) => string(random, chars, linker, code),
            Self::WriteUtf => data_output::write_utf(random, linker, code),
        }
    }
}

fn fully<R: Read + Seek>(
    range: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    if !range {
        let bytes = linker.classes.load("[B")?;
        nonnull(1, linker, code);
        code.extend([
            W::LocalGet(0),
            W::LocalGet(1),
            W::I32Const(0),
            W::LocalGet(1),
            cast(bytes),
            W::ArrayLen,
            W::Call(virtual_call(RANDOM, "readFully", WRITE_RANGE, linker)?),
        ]);
        return Ok(Vec::new());
    }
    let read = virtual_call(RANDOM, "read", READ_RANGE, linker)?;
    code.extend([
        W::Loop(BlockType::Empty),
        W::LocalGet(0),
        W::LocalGet(1),
        W::LocalGet(2),
        W::LocalGet(4),
        W::I32Add,
        W::LocalGet(3),
        W::LocalGet(4),
        W::I32Sub,
        W::Call(read),
        W::LocalTee(5),
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Empty),
    ]);
    throw(Builtin::EOFException, linker, code);
    code.extend([
        W::End,
        W::LocalGet(4),
        W::LocalGet(5),
        W::I32Add,
        W::LocalTee(4),
        W::LocalGet(3),
        W::I32LtS,
        W::BrIf(0),
        W::End,
    ]);
    Ok(vec![ValType::I32; 2])
}

fn scalar<R: Read + Seek>(
    random: u32,
    kind: WriteScalar,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    if matches!(kind, WriteScalar::Boolean | WriteScalar::Byte) {
        code.extend([W::LocalGet(0), W::LocalGet(1)]);
        if matches!(kind, WriteScalar::Boolean) {
            code.extend([W::I32Eqz, W::I32Eqz]);
        }
        code.push(W::Call(virtual_call(RANDOM, "write", "(I)V", linker)?));
        return Ok(Vec::new());
    }
    let width = data_output::scalar_bits(random, kind, linker, code)?;
    let bulk = linker.classes.target_release() >= 21;
    let bytes = linker.classes.load("[B")?;
    let write = virtual_call(
        RANDOM,
        "write",
        if bulk { WRITE_RANGE } else { "(I)V" },
        linker,
    )?;
    for index in 0..width {
        if bulk {
            field(random, DATA_BYTES, 0, code);
            code.extend([cast(bytes), W::I32Const(index as i32)]);
        } else {
            code.push(W::LocalGet(0));
        }
        data_output::packed_byte(width, index, 2, code);
        if bulk {
            code.push(W::ArraySet(bytes));
        } else {
            code.extend([W::I32Const(255), W::I32And, W::Call(write)]);
        }
    }
    if bulk {
        code.push(W::LocalGet(0));
        field(random, DATA_BYTES, 0, code);
        code.extend([W::I32Const(0), W::I32Const(width as i32), W::Call(write)]);
    }
    Ok(vec![ValType::I64])
}

fn string<R: Read + Seek>(
    random: u32,
    wide: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const TEXT: u32 = 2;
    const LENGTH: u32 = 3;
    const BYTES: u32 = 4;
    const INDEX: u32 = 5;
    const UNIT: u32 = 6;
    let bytes = linker.classes.load("[B")?;
    let chars = linker.classes.load("[C")?;
    let string = linker.runtime_string();
    nonnull(1, linker, code);
    field(string, 0, 1, code);
    code.extend([
        W::LocalTee(TEXT),
        cast(chars),
        W::ArrayLen,
        W::LocalTee(LENGTH),
        W::I32Const(i32::from(wide)),
        W::I32Shl,
        W::ArrayNewDefault(bytes),
        W::LocalSet(BYTES),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(INDEX),
        W::LocalGet(LENGTH),
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(TEXT),
        cast(chars),
        W::LocalGet(INDEX),
        W::ArrayGetU(chars),
        W::LocalSet(UNIT),
        W::LocalGet(BYTES),
        cast(bytes),
        W::LocalGet(INDEX),
    ]);
    if wide {
        code.extend([
            W::I32Const(1),
            W::I32Shl,
            W::LocalGet(UNIT),
            W::I32Const(8),
            W::I32ShrU,
            W::ArraySet(bytes),
            W::LocalGet(BYTES),
            cast(bytes),
            W::LocalGet(INDEX),
            W::I32Const(1),
            W::I32Shl,
            W::I32Const(1),
            W::I32Add,
        ]);
    }
    let (write, _) = linker.special_call(
        random,
        &MethodRef {
            class: RANDOM.name().into(),
            name: "write".into(),
            descriptor: WRITE_RANGE.into(),
        },
        false,
    )?;
    code.extend([
        W::LocalGet(UNIT),
        W::ArraySet(bytes),
        W::LocalGet(INDEX),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(INDEX),
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(0),
        W::LocalGet(BYTES),
        W::I32Const(0),
        W::LocalGet(LENGTH),
        W::I32Const(i32::from(wide)),
        W::I32Shl,
        W::Call(write),
    ]);
    Ok(vec![
        PAYLOAD,
        ValType::I32,
        PAYLOAD,
        ValType::I32,
        ValType::I32,
    ])
}

fn line<R: Read + Seek>(
    random: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const BUILDER: u32 = 1;
    const BYTE: u32 = 2;
    const CURSOR: u32 = 3;
    let builder = linker.builtin_instance(Builtin::StringBuilder);
    let init = linker
        .construct(
            random,
            &MethodRef {
                class: Builtin::StringBuilder.name().into(),
                name: "<init>".into(),
                descriptor: "()V".into(),
            },
            builder,
            builder,
        )?
        .expect("StringBuilder constructor");
    let append = virtual_call(
        Builtin::StringBuilder,
        "append",
        "(C)Ljava/lang/StringBuilder;",
        linker,
    )?;
    let length = virtual_call(Builtin::StringBuilder, "length", "()I", linker)?;
    let to_string = virtual_call(
        Builtin::StringBuilder,
        "toString",
        "()Ljava/lang/String;",
        linker,
    )?;
    let pointer = virtual_call(RANDOM, "getFilePointer", "()J", linker)?;
    let seek = virtual_call(RANDOM, "seek", "(J)V", linker)?;
    // Both the line body and CR lookahead must use the subclass's read().
    let read = virtual_call(RANDOM, "read", "()I", linker)?;
    code.extend([
        W::StructNewDefault(builder),
        W::LocalTee(BUILDER),
        W::Call(init),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
    ]);
    code.extend([W::LocalGet(0), W::Call(read)]);
    code.extend([
        W::LocalTee(BYTE),
        W::I32Const(-1),
        W::I32Eq,
        W::LocalGet(BYTE),
        W::I32Const(10),
        W::I32Eq,
        W::I32Or,
        W::BrIf(1),
        W::LocalGet(BYTE),
        W::I32Const(13),
        W::I32Eq,
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::Call(pointer),
        W::LocalSet(CURSOR),
    ]);
    code.extend([W::LocalGet(0), W::Call(read)]);
    code.extend([
        W::I32Const(10),
        W::I32Ne,
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::LocalGet(CURSOR),
        W::Call(seek),
        W::End,
        W::Br(2),
        W::End,
        W::LocalGet(BUILDER),
        W::LocalGet(BYTE),
        W::Call(append),
        W::Drop,
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(BYTE),
        W::I32Const(-1),
        W::I32Eq,
        W::LocalGet(BUILDER),
        W::Call(length),
        W::I32Eqz,
        W::I32And,
        W::If(BlockType::Result(PAYLOAD)),
        W::RefNull(NULL_REF),
        W::Else,
        W::LocalGet(BUILDER),
        W::Call(to_string),
        W::End,
    ]);
    Ok(vec![PAYLOAD, ValType::I32, ValType::I64])
}
