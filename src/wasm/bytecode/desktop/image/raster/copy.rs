//! Copy scanlines through the sample or transfer-array API. A temporary
//! row keeps horizontal overlap safe and bounds scratch space to one row.
use super::*;
use crate::wasm::bytecode::documents::{cast, nonnull, throw};

const IMAGE: Builtin = Builtin::Desktop(BufferedImage);
const SOURCE: Builtin = Builtin::Desktop(Raster);
const DEST: Builtin = Builtin::Desktop(WritableRaster);
const SRC: u32 = 4;
const DST: u32 = 5;
const ROW: u32 = 6;
const SX: u32 = 7;
const SY: u32 = 8;
const DX: u32 = 9;
const DY: u32 = 10;
const WIDE: u32 = 11;
const HIGH: u32 = 12;
const START: u32 = 13;
const END: u32 = 14;

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Op {
    SetRect(bool),
    Transfer,
    Region,
    CopyData,
    SetData,
}

impl Op {
    pub(super) fn emit<R: Read + Seek>(
        self,
        l: &mut Linker<R>,
        c: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        let raster = l.classes.load_builtin(SOURCE);
        let image_raster = |l: &mut Linker<R>| virtual_call(IMAGE, "getRaster", RASTER_TYPE, l);
        match self {
            Self::SetRect(false) => {
                c.extend([
                    W::LocalGet(0),
                    W::I32Const(0),
                    W::I32Const(0),
                    W::LocalGet(1),
                    W::Call(virtual_call(
                        DEST,
                        "setRect",
                        "(IILjava/awt/image/Raster;)V",
                        l,
                    )?),
                ]);
                return Ok(vec![]);
            }
            Self::SetRect(true) | Self::Transfer => {
                nonnull(3, l, c);
                c.extend([
                    W::LocalGet(3),
                    W::LocalSet(SRC),
                    W::LocalGet(0),
                    W::LocalSet(DST),
                ]);
            }
            Self::SetData => {
                c.extend([
                    W::LocalGet(0),
                    W::Call(image_raster(l)?),
                    W::LocalGet(1),
                    W::Call(virtual_call(
                        DEST,
                        "setRect",
                        "(Ljava/awt/image/Raster;)V",
                        l,
                    )?),
                ]);
                return Ok(vec![]);
            }
            Self::Region | Self::CopyData => {
                if matches!(self, Self::CopyData) {
                    c.extend([
                        W::LocalGet(1),
                        W::RefIsNull,
                        W::If(BlockType::Empty),
                        W::LocalGet(0),
                        W::Call(virtual_call(IMAGE, "getData", RASTER_PARENT, l)?),
                        W::Return,
                        W::End,
                    ]);
                } else {
                    nonnull(1, l, c);
                }
                c.extend([W::LocalGet(0), W::Call(image_raster(l)?), W::LocalSet(SRC)]);
                if matches!(self, Self::Region) {
                    // getData(Rectangle) returns a new root, not a translated child.
                    let rect = l.builtin_instance(rectangle::OWNER);
                    c.push(W::LocalGet(SRC));
                    for size in [rectangle::WIDTH, rectangle::HEIGHT] {
                        rectangle::get(rect, 1, size, c);
                    }
                    c.extend([
                        W::Call(virtual_call(
                            SOURCE,
                            "createCompatibleWritableRaster",
                            "(II)Ljava/awt/image/WritableRaster;",
                            l,
                        )?),
                        W::LocalSet(DST),
                    ]);
                    for (coord, origin, translate) in [
                        (rectangle::X, MIN_X, TRANSLATE_X),
                        (rectangle::Y, MIN_Y, TRANSLATE_Y),
                    ] {
                        for field_index in [origin, translate] {
                            c.extend([W::LocalGet(DST), cast(raster)]);
                            rectangle::get(rect, 1, coord, c);
                            c.push(W::StructSet {
                                struct_type_index: raster,
                                field_index,
                            });
                        }
                    }
                } else {
                    c.extend([W::LocalGet(1), W::LocalSet(DST)]);
                }
            }
        }
        for (axis, min, size) in [(0, MIN_X, WIDTH), (1, MIN_Y, HEIGHT)] {
            if matches!(self, Self::Region) {
                read_at(raster, DST, min, c);
                c.extend([W::LocalTee(SX + axis), W::LocalSet(DX + axis)]);
                read_at(raster, DST, size, c);
                c.push(W::LocalSet(WIDE + axis));
            } else {
                // Widen the translated interval before testing or clipping it.
                let delta = || match self {
                    Self::CopyData => W::I32Const(0),
                    _ => W::LocalGet(axis + 1),
                };
                read_at(raster, SRC, min, c);
                c.extend([
                    W::I64ExtendI32S,
                    delta(),
                    W::I64ExtendI32S,
                    W::I64Add,
                    W::LocalTee(START),
                ]);
                read_at(raster, SRC, size, c);
                c.extend([
                    W::I64ExtendI32S,
                    W::I64Add,
                    W::LocalSet(END),
                    W::LocalGet(START),
                ]);
                read_at(raster, DST, min, c);
                c.extend([W::I64ExtendI32S, W::I64LtS, W::If(BlockType::Empty)]);
                if matches!(self, Self::Transfer) {
                    throw(Builtin::ArrayIndexOutOfBoundsException, l, c);
                } else {
                    read_at(raster, DST, min, c);
                    c.extend([W::I64ExtendI32S, W::LocalSet(START)]);
                }
                c.extend([W::End, W::LocalGet(END)]);
                read_at(raster, DST, min, c);
                read_at(raster, DST, size, c);
                c.extend([
                    W::I32Add,
                    W::I64ExtendI32S,
                    W::I64GtS,
                    W::If(BlockType::Empty),
                ]);
                if matches!(self, Self::Transfer) {
                    throw(Builtin::ArrayIndexOutOfBoundsException, l, c);
                } else {
                    read_at(raster, DST, min, c);
                    read_at(raster, DST, size, c);
                    c.extend([W::I32Add, W::I64ExtendI32S, W::LocalSet(END)]);
                }
                c.extend([
                    W::End,
                    W::LocalGet(START),
                    W::LocalGet(END),
                    W::I64GeS,
                    W::If(BlockType::Empty),
                ]);
                if matches!(self, Self::CopyData) {
                    c.push(W::LocalGet(DST));
                }
                c.extend([
                    W::Return,
                    W::End,
                    W::LocalGet(END),
                    W::LocalGet(START),
                    W::I64Sub,
                    W::I32WrapI64,
                    W::LocalSet(WIDE + axis),
                    W::LocalGet(START),
                    W::I32WrapI64,
                    W::LocalTee(DX + axis),
                    delta(),
                    W::I32Sub,
                    W::LocalSet(SX + axis),
                ]);
            }
        }
        if matches!(self, Self::SetRect(_)) {
            // Preserve fractional samples across each row. The source model
            // determines the Java overload even when the destination differs.
            c.extend([
                W::LocalGet(SRC),
                W::Call(virtual_call(SOURCE, "getSampleModel", GET, l)?),
                W::Call(virtual_call(
                    Builtin::Desktop(SampleModel),
                    "getDataType",
                    "()I",
                    l,
                )?),
                W::LocalSet(15),
            ]);
            for (ty, array) in [(4, "[F"), (5, "[D"), (3, "[I")] {
                if ty != 3 {
                    c.extend([
                        W::LocalGet(15),
                        W::I32Const(ty),
                        W::I32Eq,
                        W::If(BlockType::Empty),
                    ]);
                }
                rows(
                    virtual_call(SOURCE, "getPixels", &format!("(IIII{array}){array}"), l)?,
                    virtual_call(DEST, "setPixels", &format!("(IIII{array})V"), l)?,
                    c,
                );
                if ty != 3 {
                    c.push(W::Else);
                }
            }
            c.extend([W::End, W::End]);
        } else {
            rows(
                virtual_call(
                    SOURCE,
                    "getDataElements",
                    "(IIIILjava/lang/Object;)Ljava/lang/Object;",
                    l,
                )?,
                virtual_call(DEST, "setDataElements", "(IIIILjava/lang/Object;)V", l)?,
                c,
            );
        }
        if matches!(self, Self::Region | Self::CopyData) {
            c.push(W::LocalGet(DST));
        }
        let mut locals = if matches!(self, Self::SetRect(true) | Self::Transfer) {
            vec![]
        } else {
            vec![ValType::I32; 2]
        };
        locals.extend([PAYLOAD; 3]);
        locals.extend([ValType::I32; 6]);
        locals.extend([ValType::I64; 2]);
        if matches!(self, Self::SetRect(_)) {
            locals.push(ValType::I32);
        }
        Ok(locals)
    }
}

fn rows(get: u32, set: u32, c: &mut Vec<W<'static>>) {
    c.push(W::Loop(BlockType::Empty));
    for (obj, x, y, method) in [(SRC, SX, SY, get), (DST, DX, DY, set)] {
        c.extend([
            W::LocalGet(obj),
            W::LocalGet(x),
            W::LocalGet(y),
            W::LocalGet(WIDE),
            W::I32Const(1),
            W::LocalGet(ROW),
            W::Call(method),
        ]);
        if obj == SRC {
            c.push(W::LocalSet(ROW));
        }
        c.extend([W::LocalGet(y), W::I32Const(1), W::I32Add, W::LocalSet(y)]);
    }
    c.extend([
        W::LocalGet(HIGH),
        W::I32Const(1),
        W::I32Sub,
        W::LocalTee(HIGH),
        W::BrIf(0),
        W::End,
    ]);
}
