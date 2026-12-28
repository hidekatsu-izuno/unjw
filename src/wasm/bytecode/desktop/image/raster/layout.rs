//! Sample model identity follows the public layout. Storage kinds may differ
//! for otherwise equal models (for example, premultiplied and straight ARGB).
use super::*;
use crate::wasm::bytecode::{documents::cast, streams};

const MODEL: Builtin = Builtin::Desktop(SampleModel);
const COMPONENT: Builtin = Builtin::Desktop(ComponentSampleModel);
const PACKED: Builtin = Builtin::Desktop(SinglePixelPackedSampleModel);

pub(super) fn emit<R: Read + Seek>(
    owner: Class,
    class: u32,
    hash: bool,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let layout = Builtin::Desktop(owner);
    if hash {
        return hash_code(owner, l, c);
    }
    c.extend([
        W::LocalGet(1),
        W::RefTestNonNull(HeapType::Concrete(class)),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::Return,
        W::End,
    ]);
    for field in [WIDTH, HEIGHT] {
        read(class, field, c);
        read_at(class, 1, field, c);
        c.push(W::I32Eq);
        if field == HEIGHT {
            c.push(W::I32And);
        }
    }
    let mut properties = vec![
        (MODEL, "getDataType"),
        (MODEL, "getNumBands"),
        (layout, "getScanlineStride"),
    ];
    match owner {
        ComponentSampleModel => properties.push((COMPONENT, "getPixelStride")),
        MultiPixelPackedSampleModel => {
            properties.extend([(layout, "getPixelBitStride"), (layout, "getDataBitOffset")])
        }
        _ => {}
    }
    for (ty, name) in properties {
        let get = virtual_call(ty, name, "()I", l)?;
        c.extend([
            W::LocalGet(0),
            W::Call(get),
            W::LocalGet(1),
            W::Call(get),
            W::I32Eq,
            W::I32And,
        ]);
    }
    if owner == ComponentSampleModel {
        let banks = virtual_call(COMPONENT, "getBankIndices", "()[I", l)?;
        let arrays = Builtin::Streams(streams::Class::Arrays);
        c.extend([
            W::LocalGet(0),
            W::Call(banks),
            W::LocalGet(1),
            W::Call(banks),
            W::Call(static_call(class, arrays, "equals", "([I[I)Z", l)?),
            W::I32And,
        ]);
    }
    // Packed masks uniquely
    // determine bit offsets and sizes, including reordered subsets.
    if owner != MultiPixelPackedSampleModel {
        let name = if owner == ComponentSampleModel {
            "getBandOffsets"
        } else {
            "getBitMasks"
        };
        let get = virtual_call(layout, name, "()[I", l)?;
        let arrays = Builtin::Streams(streams::Class::Arrays);
        c.extend([
            W::LocalGet(0),
            W::Call(get),
            W::LocalGet(1),
            W::Call(get),
            W::Call(static_call(class, arrays, "equals", "([I[I)Z", l)?),
            W::I32And,
        ]);
    }
    Ok(vec![])
}

// Each Java hash step shifts the previous result left eight bits and
// XORs one integer. Only the last four steps can affect the 32-bit result.
fn hash_code<R: Read + Seek>(
    owner: Class,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    if matches!(owner, ComponentSampleModel | PixelInterleavedSampleModel) {
        let class = l.classes.load_builtin(COMPONENT);
        banded::explicit(class, c);
        banded::hash(class, l.classes.load("[I")?, c);
        c.extend([W::Return, W::End]);
    }
    let stride = virtual_call(Builtin::Desktop(owner), "getScanlineStride", "()I", l)?;
    match owner {
        ComponentSampleModel | PixelInterleavedSampleModel => {
            // Last bank index 0, one bank, scanline stride, pixel stride.
            c.extend([
                W::I32Const(1 << 16),
                W::LocalGet(0),
                W::Call(stride),
                W::I32Const(8),
                W::I32Shl,
                W::I32Xor,
                W::LocalGet(0),
                W::Call(virtual_call(COMPONENT, "getPixelStride", "()I", l)?),
                W::I32Xor,
            ]);
            if owner == PixelInterleavedSampleModel {
                c.extend([W::I32Const(1), W::I32Xor]);
            }
        }
        MultiPixelPackedSampleModel => {
            packed::hash(l.classes.load_builtin(Builtin::Desktop(owner)), c);
            // Pixels per byte, element size in bits, bit offset 0, row stride.
            c.extend([
                W::I32Const(8),
                W::LocalGet(0),
                W::Call(virtual_call(
                    Builtin::Desktop(owner),
                    "getPixelBitStride",
                    "()I",
                    l,
                )?),
                W::I32DivU,
                W::I32Const(24),
                W::I32Shl,
                W::I32Const(8 << 16),
                W::I32Xor,
                W::LocalGet(0),
                W::Call(stride),
                W::I32Xor,
            ]);
        }
        SinglePixelPackedSampleModel => {
            // For a one-band subset the last bit offset also survives.
            const SIZES: u32 = 1;
            const INDEX: u32 = 2;
            const MAX: u32 = 3;
            const SIZE: u32 = 4;
            const HASH: u32 = 5;
            let ints = l.classes.load("[I")?;
            c.extend([
                W::LocalGet(0),
                W::Call(virtual_call(PACKED, "getSampleSize", "()[I", l)?),
                W::LocalTee(SIZES),
                cast(ints),
                W::ArrayLen,
                W::I32Const(1),
                W::I32Eq,
                W::If(BlockType::Empty),
                W::LocalGet(0),
                W::Call(virtual_call(PACKED, "getBitOffsets", "()[I", l)?),
                cast(ints),
                W::I32Const(0),
                W::ArrayGet(ints),
                W::LocalSet(HASH),
                W::End,
                W::Loop(BlockType::Empty),
                W::LocalGet(SIZES),
                cast(ints),
                W::LocalGet(INDEX),
                W::ArrayGet(ints),
                W::LocalTee(SIZE),
                W::LocalGet(MAX),
                W::I32GtU,
                W::If(BlockType::Empty),
                W::LocalGet(SIZE),
                W::LocalSet(MAX),
                W::End,
                W::LocalGet(HASH),
                W::I32Const(8),
                W::I32Shl,
                W::LocalGet(SIZE),
                W::I32Xor,
                W::LocalSet(HASH),
                W::LocalGet(INDEX),
                W::I32Const(1),
                W::I32Add,
                W::LocalTee(INDEX),
                W::LocalGet(SIZES),
                cast(ints),
                W::ArrayLen,
                W::I32LtU,
                W::BrIf(0),
                W::End,
                W::LocalGet(HASH),
                W::I32Const(8),
                W::I32Shl,
                W::LocalGet(MAX),
                W::I32Xor,
                W::I32Const(8),
                W::I32Shl,
                W::LocalGet(0),
                W::Call(stride),
                W::I32Xor,
            ]);
            return Ok(vec![
                PAYLOAD,
                ValType::I32,
                ValType::I32,
                ValType::I32,
                ValType::I32,
            ]);
        }
        _ => unreachable!(),
    }
    Ok(vec![])
}
