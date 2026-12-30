//! Project the native BigInteger into its sign and unsigned byte magnitude.

use super::*;
use crate::wasm::archive_runtime::{Import, big_integer as op};

pub(super) fn write_integer<R: Read + Seek>(
    stream: u32,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    use W::*;
    // The four historical cache fields always carry their uninitialized values.
    for cache in [-1, -1, -2, -2] {
        primitive(stream, b'I', [I32Const(cache)], linker, code)?;
    }
    let mut sign = Vec::new();
    field(class, 0, 1, &mut sign);
    sign.extend([
        RefAsNonNull,
        I32Const(op::SIGN),
        I32Const(0),
        Call(linker.import(Import::BigIntegerRead)),
        I32WrapI64,
    ]);
    primitive(stream, b'I', sign, linker, code)?;

    let bytes = linker.classes.load("[B")?;
    let (magnitude, length, trimmed) = (2, 3, 4);
    field(class, 0, 1, code);
    code.extend([
        RefAsNonNull,
        I32Const(op::ABS),
        I32Const(0),
        Call(linker.import(Import::BigIntegerUnary)),
        RefAsNonNull,
        I32Const(0),
        ArrayNewDefault(bytes),
        Call(linker.import(Import::BigIntegerToBytes)),
        LocalTee(magnitude),
        cast(bytes),
        // abs().toByteArray() has one sign byte for zero and high-bit magnitudes.
        I32Const(0),
        ArrayGetU(bytes),
        I32Eqz,
        If(BlockType::Empty),
        LocalGet(magnitude),
        cast(bytes),
        ArrayLen,
        I32Const(1),
        I32Sub,
        LocalTee(length),
        ArrayNewDefault(bytes),
        LocalTee(trimmed),
        cast(bytes),
        I32Const(0),
        LocalGet(magnitude),
        cast(bytes),
        I32Const(1),
        LocalGet(length),
        ArrayCopy {
            array_type_index_dst: bytes,
            array_type_index_src: bytes,
        },
        LocalGet(trimmed),
        LocalSet(magnitude),
        End,
    ]);
    write_member([LocalGet(magnitude)], linker, code);
    tag(stream, TC_ENDBLOCKDATA, linker, code)?;
    Ok(vec![PAYLOAD, ValType::I32, PAYLOAD])
}
