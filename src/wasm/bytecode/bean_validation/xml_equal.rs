//! Compare two XML text slots without materializing strings or enum arrays.
//! Arguments are factory context, left/right slot, regexp flag and the
//! precomputed equality of the deployment defaults.
use super::*;
use crate::wasm::bytecode::arrays::content::arrays_call;

pub(super) fn xml_equal<R: Read + Seek>(l: &mut Linker<R>, c: &mut Code) -> Result<Vec<ValType>> {
    const LENGTH: u32 = 5;
    const MASK: u32 = 6;
    const HEADER: u32 = 7;
    let array = l.classes.load("[Ljava/lang/Object;")?;
    let read = static_call(0, B(DescriptorImpl), "unjwXmlInteger", XML_INTEGER, l)?;
    c.extend([
        W::LocalGet(0),
        W::RefIsNull,
        W::If(EMPTY),
        W::LocalGet(4),
        W::Return,
        W::End,
    ]);
    // The sign bit records an exclusive decimal limit or the presence
    // of a regexp flag header. In either case a mismatch is significant.
    for slot in [1, 2] {
        c.extend([
            W::LocalGet(0),
            W::LocalGet(slot),
            W::I32Const(4),
            W::I32Add,
            W::I32Const(0),
            W::Call(read),
        ]);
        if slot == 1 {
            c.push(W::LocalTee(LENGTH));
        }
    }
    c.extend([
        W::I32Ne,
        W::If(EMPTY),
        W::I32Const(0),
        W::Return,
        W::End,
        W::LocalGet(0),
        cast(array),
        W::I32Const(0),
        W::ArrayGet(array),
        W::LocalSet(MASK),
        W::LocalGet(3),
        W::LocalGet(LENGTH),
        W::I32Const(0),
        W::I32LtS,
        W::I32And,
        W::LocalSet(HEADER),
        W::LocalGet(LENGTH),
        W::I32Const(i32::MAX),
        W::I32And,
        W::LocalSet(LENGTH),
    ]);
    for slot in [1, 2] {
        // Replace this slot number with the absolute UTF-8 start.
        c.extend([
            W::LocalGet(0),
            W::LocalGet(slot),
            W::I32Const(0),
            W::Call(read),
            W::LocalSet(slot),
            W::LocalGet(MASK),
            W::LocalGet(HEADER),
            W::If(BlockType::Result(ValType::I32)),
            // Include ordered flag ordinals, count and OR mask in the
            // compared range. Equal masks alone do not imply equal flags.
            W::LocalGet(slot),
            W::I32Const(5),
            W::I32Sub,
            W::LocalGet(0),
            W::LocalGet(slot),
            W::I32Const(5),
            W::I32Sub,
            W::I32Const(0),
            W::Call(read),
            W::I32Sub,
            W::Else,
            W::LocalGet(slot),
            W::End,
            W::LocalGet(slot),
            W::LocalGet(LENGTH),
            W::I32Add,
        ]);
    }
    c.push(W::Call(arrays_call("equals", "([BII[BII)Z", l)?));
    Ok(vec![ValType::I32, PAYLOAD, ValType::I32])
}
