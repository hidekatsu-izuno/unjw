//! In-place alpha conversion. A raster keeps its layout and storage, while
//! the returned ColorModel describes how to interpret the new samples.
use super::*;
use crate::wasm::bytecode::{
    desktop::image_op::{begin, end},
    documents::{cast, nonnull, throw},
};
use W::*;
type Code = Vec<W<'static>>;
const CM: Builtin = Builtin::Desktop(ColorModel);
const IMAGE: Builtin = Builtin::Desktop(BufferedImage);
const RASTER: Builtin = Builtin::Desktop(Raster);
const WRITABLE: Builtin = Builtin::Desktop(WritableRaster);
const E: BlockType = BlockType::Empty;
const INT: ValType = ValType::I32;
pub(super) const DESC: &str = "(Ljava/awt/image/WritableRaster;Z)Ljava/awt/image/ColorModel;";
// Direct and component models with no dedicated premultiplied format code.
const EXTRA_PRE: u32 = 7;

pub(super) fn extra<R: Read + Seek>(l: &mut Linker<R>, c: &mut Code) {
    for owner in [DirectColorModel, ComponentColorModel] {
        let id = l.classes.load_builtin(Builtin::Desktop(owner));
        c.extend([LocalGet(0), RefTestNonNull(HeapType::Concrete(id)), If(E)]);
        if owner == DirectColorModel {
            // CUSTOM is beyond FORMATS. Falling through on a false flag
            // would pick the last table entry (associated 16-bit gray).
            read(id, FORMAT, c);
            c.extend([I32Const(direct::CUSTOM), I32Eq, If(E)]);
            read(id, EXTRA_PRE, c);
            c.extend([Return, End]);
        }
        read(id, EXTRA_PRE, c);
        c.extend([If(E), I32Const(1), Return, End, End]);
    }
}

pub(super) fn image<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let cm = l.classes.load_builtin(CM);
    c.extend([
        LocalGet(0),
        Call(virtual_call(IMAGE, "getColorModel", MODEL_RESULT, l)?),
        LocalTee(2),
        Call(virtual_call(CM, "hasAlpha", "()Z", l)?),
        I32Eqz,
        If(E),
        Return,
        End,
        LocalGet(2),
        Call(virtual_call(CM, "isAlphaPremultiplied", "()Z", l)?),
        LocalGet(1),
        I32Eq,
        If(E),
        Return,
        End,
        LocalGet(2),
        LocalGet(0),
        Call(virtual_call(
            IMAGE,
            "getRaster",
            "()Ljava/awt/image/WritableRaster;",
            l,
        )?),
        LocalGet(1),
        Call(virtual_call(CM, "coerceData", DESC, l)?),
        LocalSet(2),
    ]);
    write(class, MODEL, [LocalGet(2)], c);
    // getType() still reports the original raster kind, even when the
    // conversion switches the active image storage between ARGB and ARGB_PRE.
    let mut format = vec![];
    read_at(cm, 2, FORMAT, &mut format);
    write(class, KIND, format, c);
    Ok(vec![PAYLOAD])
}

pub(super) fn model<R: Read + Seek>(
    owner: Class,
    class: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    if owner == ColorModel {
        throw(Builtin::UnsupportedOperationException, l, c);
        return Ok(vec![]);
    }
    const WIDE: u32 = 3;
    const HIGH: u32 = 4;
    const LEFT: u32 = 5;
    const TOP: u32 = 6;
    const COLORS: u32 = 7;
    const X: u32 = 8;
    const Y: u32 = 9;
    const BAND: u32 = 10;
    const KIND_LOCAL: u32 = 11;
    const PIXEL: u32 = 12;
    const SCALE: u32 = 13;
    const ALPHA: u32 = 14;
    c.extend([
        LocalGet(0),
        Call(virtual_call(CM, "hasAlpha", "()Z", l)?),
        I32Eqz,
        LocalGet(0),
        Call(virtual_call(CM, "isAlphaPremultiplied", "()Z", l)?),
        LocalGet(2),
        I32Eq,
        I32Or,
        If(E),
        LocalGet(0),
        Return,
        End,
    ]);
    nonnull(1, l, c);
    for (slot, name) in [
        (WIDE, "getWidth"),
        (HIGH, "getHeight"),
        (LEFT, "getMinX"),
        (TOP, "getMinY"),
    ] {
        c.extend([
            LocalGet(1),
            Call(virtual_call(RASTER, name, "()I", l)?),
            LocalSet(slot),
        ]);
    }
    c.extend([
        LocalGet(0),
        Call(virtual_call(CM, "getNumColorComponents", "()I", l)?),
        LocalSet(COLORS),
        F32Const(1.0f32.into()),
        I32Const(1),
        LocalGet(0),
        LocalGet(COLORS),
        Call(virtual_call(CM, "getComponentSize", "(I)I", l)?),
        I32Shl,
        I32Const(1),
        I32Sub,
        F32ConvertI32S,
        F32Div,
        LocalSet(SCALE),
    ]);
    read(class, FORMAT, c);
    c.push(LocalSet(KIND_LOCAL));
    let direct = owner == DirectColorModel;
    let (get, set) = if direct {
        (
            virtual_call(RASTER, "getPixel", "(II[I)[I", l)?,
            virtual_call(WRITABLE, "setPixel", "(II[I)V", l)?,
        )
    } else {
        (
            virtual_call(
                RASTER,
                "getDataElements",
                "(IILjava/lang/Object;)Ljava/lang/Object;",
                l,
            )?,
            virtual_call(WRITABLE, "setDataElements", "(IILjava/lang/Object;)V", l)?,
        )
    };
    for &(ty, desc) in if direct {
        &[(3, "[I")][..]
    } else {
        &[
            (0, "[B"),
            (1, "[S"),
            (2, "[S"),
            (3, "[I"),
            (4, "[F"),
            (5, "[D"),
        ][..]
    } {
        if !direct {
            c.extend([
                LocalGet(0),
                Call(virtual_call(CM, "getTransferType", "()I", l)?),
                I32Const(ty),
                I32Eq,
                If(E),
            ]);
        }
        let array = l.classes.load(desc)?;
        let load = |c: &mut Code| match ty {
            0 | 1 => c.extend([ArrayGetU(array), F32ConvertI32S]),
            2 => c.extend([ArrayGetS(array), F32ConvertI32S]),
            3 => c.extend([ArrayGet(array), F32ConvertI32S]),
            _ => c.push(ArrayGet(array)),
        };
        let coords = || {
            [
                LocalGet(1),
                LocalGet(LEFT),
                LocalGet(X),
                I32Add,
                LocalGet(TOP),
                LocalGet(Y),
                I32Add,
                LocalGet(PIXEL),
            ]
        };
        begin(Y, HIGH, c);
        begin(X, WIDE, c);
        c.extend(coords());
        c.extend([Call(get), LocalTee(PIXEL)]);
        if !direct {
            l.checked_cast(array, PIXEL, c);
        }
        c.extend([cast(array), ArrayLen, LocalGet(COLORS), I32LeU, If(E)]);
        throw(Builtin::ArrayIndexOutOfBoundsException, l, c);
        c.extend([End, LocalGet(PIXEL), cast(array), LocalGet(COLORS)]);
        load(c);
        if ty == 2 {
            c.extend([F32Const((1.0f32 / 32767.0).into()), F32Mul]);
        } else if ty < 4 {
            c.extend([LocalGet(SCALE), F32Mul]);
        }
        // A double raster must preserve the original sample precision.
        let double = ty == 5;
        let factor = if double { 15 } else { ALPHA };
        c.extend([
            LocalSet(factor),
            Block(E),
            LocalGet(2),
            I32Eqz,
            If(E),
            // Unpremultiplication leaves a zero-alpha pixel untouched.
            LocalGet(factor),
            if double {
                F64Const(0.0f64.into())
            } else {
                F32Const(0.0f32.into())
            },
            if double { F64Eq } else { F32Eq },
            BrIf(1),
            if double {
                F64Const(1.0f64.into())
            } else {
                F32Const(1.0f32.into())
            },
            LocalGet(factor),
            if double { F64Div } else { F32Div },
            LocalSet(factor),
            End,
        ]);
        begin(BAND, COLORS, c);
        for _ in 0..2 {
            c.extend([LocalGet(PIXEL), cast(array), LocalGet(BAND)]);
        }
        load(c);
        c.extend([LocalGet(factor), if double { F64Mul } else { F32Mul }]);
        if ty < 4 {
            c.extend([F32Const(0.5f32.into()), F32Add, I32TruncSatF32S]);
        }
        c.push(ArraySet(array));
        end(BAND, c);
        c.extend(coords());
        c.extend([Call(set), End]);
        end(X, c);
        end(Y, c);
        if !direct {
            c.push(End);
        }
    }
    if !direct {
        c.extend([
            LocalGet(KIND_LOCAL),
            I32Const(component::CUSTOM),
            I32Eq,
            If(E),
            LocalGet(KIND_LOCAL),
        ]);
        for slot in base::PIXEL_BITS..=base::FLAGS {
            read(class, slot, c);
        }
        c.extend([
            I32Const(-3),
            I32And,
            LocalGet(2),
            I32Const(1),
            I32Shl,
            I32Or,
            LocalGet(2),
            StructNew(class),
            Return,
            End,
        ]);
    }
    let (straight, pre) = if direct {
        (PACKED_ARGB, PACKED_PREMULTIPLIED)
    } else {
        (BYTE_ABGR, BYTE_ABGR_PRE)
    };
    c.extend([
        LocalGet(KIND_LOCAL),
        I32Const(straight),
        I32Sub,
        I32Const(1),
        I32LeU,
        If(BlockType::Result(PAYLOAD)),
        I32Const(pre),
        I32Const(straight),
        LocalGet(2),
        Select,
    ]);
    base::defaults(c);
    c.push(I32Const(0));
    if direct {
        read(class, direct::DETAIL, c);
    }
    c.extend([StructNew(class), Else, LocalGet(KIND_LOCAL)]);
    // Packed models retain the original application ColorSpace across coercion.
    for field in base::PIXEL_BITS..=base::FLAGS {
        read(class, field, c);
    }
    c.push(LocalGet(2));
    if direct {
        read(class, direct::DETAIL, c);
    }
    c.extend([StructNew(class), End]);
    let mut locals = vec![INT; 9];
    locals.extend([PAYLOAD, ValType::F32, ValType::F32]);
    if !direct {
        locals.push(ValType::F64);
    }
    Ok(locals)
}

// Custom gray and color-space rasters have one storage code per layout.
// Convert their packed storage on either side of the existing RGB converter.
pub(in crate::wasm::bytecode::desktop::image) fn adjust<R: Read + Seek>(
    l: &mut Linker<R>,
    c: &mut Code,
) -> Vec<ValType> {
    const MAX: u32 = 4;
    const A: u32 = 5;
    let direct = l.classes.load_builtin(Builtin::Desktop(DirectColorModel));
    let component = l
        .classes
        .load_builtin(Builtin::Desktop(ComponentColorModel));
    c.extend([
        LocalGet(2),
        RefTestNonNull(HeapType::Concrete(direct)),
        If(BlockType::Result(INT)),
    ]);
    read_at(direct, 2, EXTRA_PRE, c);
    c.extend([
        Else,
        LocalGet(2),
        RefTestNonNull(HeapType::Concrete(component)),
        If(BlockType::Result(INT)),
    ]);
    read_at(component, 2, EXTRA_PRE, c);
    c.extend([
        Else,
        I32Const(0),
        End,
        End,
        LocalGet(1), I32Const(storage::GRAY_ALPHA_PRE8), I32Eq, I32Or,
        LocalGet(1), I32Const(storage::GRAY_ALPHA_PRE16), I32Eq, I32Or,
        I32Eqz,
        If(E),
        LocalGet(0),
        Return,
        End,
    ]);
    // One-bit alpha either retains the complete color or clears it.
    c.extend([
        LocalGet(1),
        I32Const(BITMASK),
        I32Eq,
        If(E),
        LocalGet(0),
        I32Const(0),
        LocalGet(0),
        I32Const(1 << 24),
        I32And,
        Select,
        Return,
        End,
    ]);
    c.extend([
        I32Const(65535),
        I32Const(255),
        LocalGet(1),
        I32Const(gray::GRAY_ALPHA16),
        I32Eq, LocalGet(1), I32Const(storage::GRAY_ALPHA_PRE16), I32Eq, I32Or,
        Select,
        LocalSet(MAX),
    ]);
    for gray in [true, false] {
        let shift = if gray { 16 } else { 24 };
        if gray {
            c.extend([
                LocalGet(1),
                I32Const(storage::RGB8),
                I32LtU,
                LocalGet(1), I32Const(storage::GRAY_ALPHA_PRE8), I32Eq, I32Or,
                LocalGet(1), I32Const(storage::GRAY_ALPHA_PRE16), I32Eq, I32Or,
                If(BlockType::Result(INT)),
            ]);
        } else {
            c.push(Else);
        }
        c.extend([
            LocalGet(0),
            I32Const(shift),
            I32ShrU,
            LocalTee(A),
            I32Eqz,
            If(E),
            I32Const(0),
            Return,
            End,
            LocalGet(A),
            I32Const(shift),
            I32Shl,
        ]);
        for channel in (0..shift).step_by(8).take(if gray { 1 } else { 3 }) {
            // Unsigned 16-bit products plus the half-divisor fit in u32.
            c.extend([
                LocalGet(0),
                I32Const(channel),
                I32ShrU,
                LocalGet(MAX),
                I32And,
                LocalGet(A),
                LocalGet(MAX),
                LocalGet(3),
                Select,
                I32Mul,
                LocalGet(MAX),
                LocalGet(A),
                LocalGet(3),
                Select,
                I32Const(1),
                I32ShrU,
                I32Add,
                LocalGet(MAX),
                LocalGet(A),
                LocalGet(3),
                Select,
                I32DivU,
                LocalGet(MAX),
                I32And,
                I32Const(channel),
                I32Shl,
                I32Or,
            ]);
        }
    }
    c.push(End);
    vec![INT, INT]
}
