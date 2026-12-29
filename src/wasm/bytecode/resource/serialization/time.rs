//! External data in the java.time serialization delegate.
use super::*;
use crate::wasm::bytecode::{instant::static_call, zoned_date_time::Class as Time};

const REGION: i32 = 7;
const OFFSET: i32 = 8;
const EXTENDED: i32 = 127;
const QUARTER_HOUR: i32 = 900;

pub(super) fn read<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let input = Builtin::Document(documents::Class::DataInput);
    let byte = virtual_call(input, "readByte", "()B", linker)?;
    let tmp = 2;
    code.extend([
        W::LocalGet(0),
        documents::cast(class),
        W::LocalGet(1),
        W::Call(byte),
        W::LocalTee(tmp),
        W::I32Const(REGION),
        W::I32Eq,
        W::If(BlockType::Result(PAYLOAD)),
        W::LocalGet(1),
        W::Call(virtual_call(
            input,
            "readUTF",
            "()Ljava/lang/String;",
            linker,
        )?),
        W::I32Const(0),
        W::Call(static_call(
            class,
            Time::ZoneId.builtin(),
            "of",
            "(Ljava/lang/String;Z)Ljava/time/ZoneId;",
            linker,
        )?),
        W::Else,
        W::LocalGet(tmp),
        W::I32Const(OFFSET),
        W::I32Ne,
        W::If(BlockType::Empty),
    ]);
    documents::throw(
        Builtin::IoException(exceptions::io::Class::StreamCorrupted),
        linker,
        code,
    );
    code.extend([
        W::End,
        W::LocalGet(1),
        W::Call(byte),
        W::LocalTee(tmp),
        W::I32Const(EXTENDED),
        W::I32Eq,
        W::If(BlockType::Result(ValType::I32)),
        W::LocalGet(1),
        W::Call(virtual_call(input, "readInt", "()I", linker)?),
        W::Else,
        W::LocalGet(tmp),
        W::I32Const(QUARTER_HOUR),
        W::I32Mul,
        W::End,
        W::Call(static_call(
            class,
            Time::ZoneOffset.builtin(),
            "ofTotalSeconds",
            "(I)Ljava/time/ZoneOffset;",
            linker,
        )?),
        W::End,
        W::StructSet {
            struct_type_index: class,
            field_index: 0,
        },
    ]);
    Ok(vec![ValType::I32])
}

pub(super) fn write<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let output = Builtin::Document(documents::Class::DataOutput);
    let byte = virtual_call(output, "writeByte", "(I)V", linker)?;
    let offset = linker.classes.load_builtin(Time::ZoneOffset.builtin());
    let (zone, seconds) = (2, 3);
    field(class, 0, 0, code);
    code.extend([
        W::LocalTee(zone),
        W::RefTestNonNull(HeapType::Concrete(offset)),
        W::If(BlockType::Empty),
        W::LocalGet(1),
        W::I32Const(OFFSET),
        W::Call(byte),
        W::LocalGet(zone),
        W::Call(virtual_call(
            Time::ZoneOffset.builtin(),
            "getTotalSeconds",
            "()I",
            linker,
        )?),
        W::LocalTee(seconds),
        W::I32Const(QUARTER_HOUR),
        W::I32RemS,
        W::If(BlockType::Empty),
        W::LocalGet(1),
        W::I32Const(EXTENDED),
        W::Call(byte),
        W::LocalGet(1),
        W::LocalGet(seconds),
        W::Call(virtual_call(output, "writeInt", "(I)V", linker)?),
        W::Else,
        W::LocalGet(1),
        W::LocalGet(seconds),
        W::I32Const(QUARTER_HOUR),
        W::I32DivS,
        W::Call(byte),
        W::End,
        W::Else,
        W::LocalGet(1),
        W::I32Const(REGION),
        W::Call(byte),
        W::LocalGet(1),
        W::LocalGet(zone),
        W::Call(virtual_call(
            Time::ZoneId.builtin(),
            "getId",
            "()Ljava/lang/String;",
            linker,
        )?),
        W::Call(virtual_call(
            output,
            "writeUTF",
            "(Ljava/lang/String;)V",
            linker,
        )?),
        W::End,
    ]);
    Ok(vec![PAYLOAD, ValType::I32])
}
