//! Component arrays describe storage values, before conversion to sRGB.
//! Keep packed, indexed and component transfer arrays separate from ARGB.
use super::*;
use crate::wasm::bytecode::{
    desktop::image_op::{begin, end},
    documents::{cast, nonnull, throw},
    link::NULL_REF,
};
use W::*;
type Code = Vec<W<'static>>;
const E: BlockType = BlockType::Empty;
const INT: ValType = ValType::I32;
const CM: Builtin = Builtin::Desktop(ColorModel);
const BAD: Builtin = Builtin::IllegalArgumentException;
const RANGE: Builtin = Builtin::ArrayIndexOutOfBoundsException;
const UNSUPPORTED: Builtin = Builtin::UnsupportedOperationException;
const UNPACK: &str = "(Ljava/lang/Object;[II)[I";
const NORMALIZE: &str = "([II[FI)[F";
const SCALE: &str = "([FI[II)[I";
const PACK: &str = "([IILjava/lang/Object;)Ljava/lang/Object;";

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Op {
    Unpack(bool),
    Pack,
    Scale(bool),
    FromFloat(bool),
    ToFloat,
}

fn check<T: Read + Seek>(error: Builtin, l: &mut Linker<T>, c: &mut Code) {
    c.push(If(E));
    throw(error, l, c);
    c.push(End);
}

fn count<T: Read + Seek>(slot: u32, l: &mut Linker<T>, c: &mut Code) -> Result<()> {
    c.extend([
        LocalGet(0),
        Call(virtual_call(CM, "getNumComponents", "()I", l)?),
        LocalSet(slot),
    ]);
    Ok(())
}

fn bounds<T: Read + Seek>(
    slot: u32,
    array: u32,
    offset: u32,
    n: u32,
    error: Builtin,
    l: &mut Linker<T>,
    c: &mut Code,
) {
    c.extend([LocalGet(offset), I32Const(0), I32LtS]);
    check(RANGE, l, c);
    c.extend([
        LocalGet(slot),
        cast(array),
        ArrayLen,
        LocalGet(offset),
        I32Sub,
        LocalGet(n),
        I32LtS,
    ]);
    check(error, l, c);
}

fn output<T: Read + Seek>(
    slot: u32,
    array: u32,
    offset: u32,
    n: u32,
    l: &mut Linker<T>,
    c: &mut Code,
) {
    c.extend([
        LocalGet(slot),
        RefIsNull,
        If(E),
        LocalGet(offset),
        LocalGet(n),
        I32Add,
        I32Const(0),
        I32LtS,
    ]);
    check(Builtin::NegativeArraySizeException, l, c);
    c.extend([
        LocalGet(offset),
        LocalGet(n),
        I32Add,
        ArrayNewDefault(array),
        LocalSet(slot),
        End,
    ]);
}

fn transfer<T: Read + Seek>(ty: i32, l: &mut Linker<T>, c: &mut Code) -> Result<()> {
    c.extend([
        LocalGet(0),
        Call(virtual_call(CM, "getTransferType", "()I", l)?),
        I32Const(ty),
        I32Eq,
        If(E),
    ]);
    Ok(())
}

impl Op {
    pub(super) fn emit<T: Read + Seek>(
        self,
        owner: Class,
        l: &mut Linker<T>,
        c: &mut Code,
    ) -> Result<Vec<ValType>> {
        if owner == ComponentColorModel
            && matches!(self, Self::Scale(_) | Self::Pack | Self::Unpack(_))
        {
            read(l.classes.load_builtin(Builtin::Desktop(owner)), FORMAT, c);
            c.extend([I32Const(storage::XYZ8), I32Sub, I32Const(2), I32LtU]);
            check(BAD, l, c);
        }
        match self {
            Self::Unpack(_) | Self::Pack if owner == ColorModel => throw(UNSUPPORTED, l, c),
            Self::Unpack(object) => return unpack(owner, object, l, c),
            Self::Pack => return pack(owner, l, c),
            Self::Scale(normalize) => return scale(normalize, l, c),
            Self::ToFloat if owner == ComponentColorModel => {
                return component_float(true, false, l, c);
            }
            Self::FromFloat(single) if owner == ComponentColorModel => {
                return component_float(false, single, l, c);
            }
            Self::ToFloat => {
                c.extend([
                    LocalGet(0),
                    LocalGet(0),
                    LocalGet(1),
                    RefNull(NULL_REF),
                    I32Const(0),
                    Call(virtual_call(CM, "getComponents", UNPACK, l)?),
                    I32Const(0),
                    LocalGet(2),
                    LocalGet(3),
                    Call(virtual_call(CM, "getNormalizedComponents", NORMALIZE, l)?),
                ]);
            }
            Self::FromFloat(single) => {
                c.extend([
                    LocalGet(0),
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(2),
                    RefNull(NULL_REF),
                    I32Const(0),
                    Call(virtual_call(CM, "getUnnormalizedComponents", SCALE, l)?),
                    I32Const(0),
                ]);
                if single {
                    c.push(Call(virtual_call(CM, "getDataElement", "([II)I", l)?));
                } else {
                    c.extend([
                        LocalGet(3),
                        Call(virtual_call(CM, "getDataElements", PACK, l)?),
                    ]);
                }
            }
        }
        Ok(vec![])
    }
}

fn unpack<T: Read + Seek>(
    owner: Class,
    object: bool,
    l: &mut Linker<T>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    const N: u32 = 4;
    const I: u32 = 5;
    const MASK: u32 = 6;
    let ints = l.classes.load("[I")?;
    let component = owner == ComponentColorModel;
    count(N, l, c)?;
    if object {
        if !component {
            nonnull(1, l, c);
        }
        for (ty, desc) in [(0, "[B"), (1, "[S"), (3, "[I")] {
            let array = l.classes.load(desc)?;
            if component {
                c.extend([
                    LocalGet(1),
                    RefTestNonNull(HeapType::Concrete(array)),
                    If(E),
                    LocalGet(1),
                    cast(array),
                    ArrayLen,
                    LocalGet(N),
                    I32LtS,
                ]);
                check(BAD, l, c);
                output(2, ints, 3, N, l, c);
                bounds(2, ints, 3, N, BAD, l, c);
                if array == ints {
                    c.extend([
                        LocalGet(2),
                        cast(ints),
                        LocalGet(3),
                        LocalGet(1),
                        cast(ints),
                        I32Const(0),
                        LocalGet(N),
                        ArrayCopy {
                            array_type_index_dst: ints,
                            array_type_index_src: ints,
                        },
                    ]);
                } else {
                    begin(I, N, c);
                    c.extend([
                        LocalGet(2),
                        cast(ints),
                        LocalGet(3),
                        LocalGet(I),
                        I32Add,
                        LocalGet(1),
                        cast(array),
                        LocalGet(I),
                        ArrayGetU(array),
                        ArraySet(ints),
                    ]);
                    end(I, c);
                }
                c.extend([LocalGet(2), Return, End]);
            } else {
                transfer(ty, l, c)?;
                c.push(LocalGet(1));
                l.checked_cast(array, 1, c);
                c.extend([cast(array), ArrayLen, I32Eqz]);
                check(RANGE, l, c);
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    cast(array),
                    I32Const(0),
                    if ty == 3 {
                        ArrayGet(array)
                    } else {
                        ArrayGetU(array)
                    },
                    LocalGet(2),
                    LocalGet(3),
                    Call(virtual_call(CM, "getComponents", "(I[II)[I", l)?),
                    Return,
                    End,
                ]);
            }
        }
        throw(UNSUPPORTED, l, c);
        return Ok(vec![INT; 2]);
    }
    if component {
        c.extend([LocalGet(N), I32Const(1), I32Ne]);
        check(BAD, l, c);
    }
    output(2, ints, 3, N, l, c);
    if owner == IndexColorModel {
        // The palette overload accepts a three-element RGB destination
        // even when the table also has alpha.
        c.extend([
            LocalGet(2),
            cast(ints),
            ArrayLen,
            LocalGet(3),
            I32Sub,
            I32Const(3),
            I32Eq,
            If(E),
            I32Const(3),
            LocalSet(N),
            End,
        ]);
    }
    bounds(2, ints, 3, N, RANGE, l, c);
    begin(I, N, c);
    c.extend([LocalGet(2), cast(ints), LocalGet(3), LocalGet(I), I32Add]);
    match owner {
        DirectColorModel => c.extend([
            LocalGet(1),
            LocalGet(0),
            LocalGet(I),
            Call(virtual_call(
                Builtin::Desktop(PackedColorModel),
                "getMask",
                "(I)I",
                l,
            )?),
            LocalTee(MASK),
            I32And,
            LocalGet(MASK),
            I32Ctz,
            I32ShrU,
        ]),
        ComponentColorModel => c.extend([
            LocalGet(1),
            I32Const(1),
            LocalGet(0),
            I32Const(0),
            Call(virtual_call(CM, "getComponentSize", "(I)I", l)?),
            I32Shl,
            I32Const(1),
            I32Sub,
            I32And,
        ]),
        IndexColorModel => c.extend([
            LocalGet(0),
            LocalGet(1),
            Call(virtual_call(CM, "getRGB", "(I)I", l)?),
            I32Const(16),
            LocalGet(I),
            I32Const(8),
            I32Mul,
            I32Sub,
            I32ShrU,
            I32Const(255),
            I32And,
        ]),
        _ => unreachable!(),
    }
    c.push(ArraySet(ints));
    end(I, c);
    c.push(LocalGet(2));
    Ok(vec![INT; 3])
}

fn pack<T: Read + Seek>(owner: Class, l: &mut Linker<T>, c: &mut Code) -> Result<Vec<ValType>> {
    const N: u32 = 4;
    const I: u32 = 5;
    const PIXEL: u32 = 6;
    let ints = l.classes.load("[I")?;
    nonnull(1, l, c);
    count(N, l, c)?;
    bounds(
        1,
        ints,
        2,
        N,
        if owner == ComponentColorModel {
            BAD
        } else {
            RANGE
        },
        l,
        c,
    );
    if owner == IndexColorModel {
        // Supply opaque alpha without clearing the packed RGB channels.
        c.push(LocalGet(0));
        for i in 0..3 {
            c.extend([
                LocalGet(1),
                cast(ints),
                LocalGet(2),
                I32Const(i),
                I32Add,
                ArrayGet(ints),
                I32Const(16 - i * 8),
                I32Shl,
            ]);
            if i > 0 {
                c.push(I32Or);
            }
        }
        c.extend([
            LocalSet(PIXEL),
            LocalGet(N),
            I32Const(4),
            I32Eq,
            If(BlockType::Result(INT)),
            LocalGet(PIXEL),
            LocalGet(1),
            cast(ints),
            LocalGet(2),
            I32Const(3),
            I32Add,
            ArrayGet(ints),
            I32Const(24),
            I32Shl,
            I32Or,
            Else,
            LocalGet(PIXEL),
            I32Const(-16777216),
            I32Or,
            End,
            LocalGet(3),
            Call(virtual_call(
                CM,
                "getDataElements",
                "(ILjava/lang/Object;)Ljava/lang/Object;",
                l,
            )?),
        ]);
        return Ok(vec![INT; 3]);
    }
    let direct = owner == DirectColorModel;
    if direct {
        c.extend([
            LocalGet(0),
            LocalGet(1),
            LocalGet(2),
            Call(virtual_call(CM, "getDataElement", "([II)I", l)?),
            LocalSet(PIXEL),
            I32Const(1),
            LocalSet(N),
        ]);
    }
    for (ty, desc) in [(0, "[B"), (1, "[S"), (3, "[I")] {
        let array = l.classes.load(desc)?;
        transfer(ty, l, c)?;
        c.push(LocalGet(3));
        if direct {
            c.extend([RefTestNonNull(HeapType::Concrete(array)), I32Eqz]);
        } else {
            c.push(RefIsNull);
        }
        c.extend([
            If(E),
            LocalGet(N),
            ArrayNewDefault(array),
            LocalSet(3),
            End,
            LocalGet(3),
        ]);
        l.checked_cast(array, 3, c);
        c.extend([cast(array), ArrayLen, LocalGet(N), I32LtS]);
        check(RANGE, l, c);
        begin(I, N, c);
        c.extend([LocalGet(3), cast(array), LocalGet(I)]);
        if direct {
            c.push(LocalGet(PIXEL));
        } else {
            c.extend([
                LocalGet(1),
                cast(ints),
                LocalGet(2),
                LocalGet(I),
                I32Add,
                ArrayGet(ints),
            ]);
        }
        c.push(ArraySet(array));
        end(I, c);
        c.extend([LocalGet(3), Return, End]);
    }
    throw(UNSUPPORTED, l, c);
    Ok(vec![INT; 3])
}

fn maximum<T: Read + Seek>(index: u32, l: &mut Linker<T>, c: &mut Code) -> Result<()> {
    // The maximum for a 32-bit sample needs a shift wider than i32.
    c.extend([
        I64Const(1),
        LocalGet(0),
        LocalGet(index),
        Call(virtual_call(CM, "getComponentSize", "(I)I", l)?),
        I64ExtendI32U,
        I64Shl,
        I64Const(1),
        I64Sub,
        F32ConvertI64U,
    ]);
    Ok(())
}

fn scale<T: Read + Seek>(normalize: bool, l: &mut Linker<T>, c: &mut Code) -> Result<Vec<ValType>> {
    const N: u32 = 5;
    const I: u32 = 6;
    const COLORS: u32 = 7;
    const ALPHA: u32 = 8;
    let ints = l.classes.load("[I")?;
    let floats = l.classes.load("[F")?;
    let (src, dst) = if normalize {
        (ints, floats)
    } else {
        (floats, ints)
    };
    let offset = 2;
    nonnull(1, l, c);
    count(N, l, c)?;
    bounds(1, src, offset, N, BAD, l, c);
    output(3, dst, 4, N, l, c);
    bounds(3, dst, 4, N, RANGE, l, c);
    c.extend([
        LocalGet(0),
        Call(virtual_call(CM, "getNumColorComponents", "()I", l)?),
        LocalSet(COLORS),
        F32Const(1.0f32.into()),
        LocalSet(ALPHA),
        LocalGet(0),
        Call(virtual_call(CM, "isAlphaPremultiplied", "()Z", l)?),
        If(E),
        LocalGet(1),
        cast(src),
        LocalGet(offset),
        LocalGet(COLORS),
        I32Add,
        ArrayGet(src),
    ]);
    if normalize {
        c.push(F32ConvertI32U);
        maximum(COLORS, l, c)?;
        c.push(F32Div);
    }
    c.extend([LocalSet(ALPHA), End]);
    begin(I, N, c);
    c.extend([
        LocalGet(3),
        cast(dst),
        LocalGet(4),
        LocalGet(I),
        I32Add,
        LocalGet(1),
        cast(src),
        LocalGet(offset),
        LocalGet(I),
        I32Add,
        ArrayGet(src),
    ]);
    if normalize {
        c.push(F32ConvertI32U);
    }
    maximum(I, l, c)?;
    if !normalize {
        c.push(F32Mul);
    }
    c.extend([
        LocalGet(ALPHA),
        F32Const(1.0f32.into()),
        LocalGet(I),
        LocalGet(COLORS),
        I32LtU,
        Select,
    ]);
    if normalize {
        c.extend([
            F32Mul,
            F32Div,
            F32Const(0.0f32.into()),
            LocalGet(ALPHA),
            F32Const(0.0f32.into()),
            F32Ne,
            Select,
        ]);
    } else {
        c.extend([F32Mul, F32Const(0.5f32.into()), F32Add, I32TruncSatF32U]);
    }
    c.push(ArraySet(dst));
    end(I, c);
    c.push(LocalGet(3));
    Ok(vec![INT, INT, INT, ValType::F32])
}

// ComponentColorModel transfers directly between storage and normalized
// floats. In particular it multiplies by alpha before scaling to bit depth.
// Integer samples store fractions of the declared component range.
// Decode after unpremultiplication and encode before premultiplication.
// Floating point transfers already use the color space's native units.
fn application_range<T: Read + Seek>(
    normalize: bool,
    index: u32,
    colors: u32,
    l: &mut Linker<T>,
    c: &mut Code,
) -> Result<()> {
    const VALUE: u32 = 9;
    const MIN: u32 = 10;
    let class = l
        .classes
        .load_builtin(Builtin::Desktop(ComponentColorModel));
    c.push(LocalSet(VALUE));
    read(class, FORMAT, c);
    c.extend([
        I32Const(component::CUSTOM),
        I32Eq,
        LocalGet(index),
        LocalGet(colors),
        I32LtU,
        I32And,
        If(E),
    ]);
    component::application_space(class, l, c);
    c.push(If(E));
    read(class, base::SPACE, c);
    c.extend([
        LocalGet(index),
        Call(virtual_call(color_space::SPACE, "getMinValue", "(I)F", l)?),
        LocalSet(MIN),
        LocalGet(VALUE),
    ]);
    if !normalize {
        c.extend([LocalGet(MIN), F32Sub]);
    }
    read(class, base::SPACE, c);
    c.extend([
        LocalGet(index),
        Call(virtual_call(color_space::SPACE, "getMaxValue", "(I)F", l)?),
        LocalGet(MIN),
        F32Sub,
    ]);
    if normalize {
        c.extend([F32Mul, LocalGet(MIN), F32Add]);
    } else {
        c.extend([
            F32Div,
            F32Const(0.0f32.into()),
            F32Max,
            F32Const(1.0f32.into()),
            F32Min,
        ]);
    }
    c.extend([LocalSet(VALUE), End, End, LocalGet(VALUE)]);
    Ok(())
}

fn component_float<T: Read + Seek>(
    normalize: bool,
    single: bool,
    l: &mut Linker<T>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    const N: u32 = 4;
    const I: u32 = 5;
    const COLORS: u32 = 6;
    const ALPHA: u32 = 7;
    const XYZ: u32 = 8;
    let floats = l.classes.load("[F")?;
    count(N, l, c)?;
    if single {
        c.extend([LocalGet(N), I32Const(1), I32Ne]);
        check(BAD, l, c);
    }
    nonnull(1, l, c);
    if normalize {
        output(2, floats, 3, N, l, c);
        bounds(2, floats, 3, N, RANGE, l, c);
    } else {
        bounds(1, floats, 2, N, RANGE, l, c);
    }
    read(
        l.classes
            .load_builtin(Builtin::Desktop(ComponentColorModel)),
        FORMAT,
        c,
    );
    c.extend([
        I32Const(storage::XYZ8),
        I32Sub,
        I32Const(2),
        I32LtU,
        LocalSet(XYZ),
        LocalGet(0),
        Call(virtual_call(CM, "getNumColorComponents", "()I", l)?),
        LocalSet(COLORS),
        F32Const(1.0f32.into()),
        LocalSet(ALPHA),
    ]);
    for (ty, desc) in [
        (0, "[B"),
        (1, "[S"),
        (2, "[S"),
        (3, "[I"),
        (4, "[F"),
        (5, "[D"),
    ] {
        if single && (ty == 2 || ty >= 4) {
            transfer(ty, l, c)?;
            throw(BAD, l, c);
            c.push(End);
            continue;
        }
        let array = l.classes.load(desc)?;
        transfer(ty, l, c)?;
        if !normalize && !single {
            c.extend([
                LocalGet(3),
                RefIsNull,
                If(E),
                LocalGet(N),
                ArrayNewDefault(array),
                LocalSet(3),
                End,
            ]);
        }
        if !single {
            let slot = if normalize { 1 } else { 3 };
            c.push(LocalGet(slot));
            l.checked_cast(array, slot, c);
            c.extend([cast(array), ArrayLen, LocalGet(N), I32LtS]);
            check(RANGE, l, c);
        }
        let load = |i, c: &mut Code| {
            c.extend([LocalGet(1), cast(array), LocalGet(i)]);
            match ty {
                0 | 1 => c.extend([ArrayGetU(array), F32ConvertI32S]),
                2 => c.extend([ArrayGetS(array), F32ConvertI32S]),
                3 => c.extend([ArrayGet(array), F32ConvertI32U]),
                4 => c.push(ArrayGet(array)),
                _ => c.extend([ArrayGet(array), F32DemoteF64]),
            }
        };
        let scale = |i, l: &mut Linker<T>, c: &mut Code| -> Result<()> {
            match ty {
                2 => c.push(F32Const(32767.0f32.into())),
                4 | 5 => c.push(F32Const(1.0f32.into())),
                _ => maximum(i, l, c)?,
            }
            Ok(())
        };
        c.extend([
            LocalGet(0),
            Call(virtual_call(CM, "isAlphaPremultiplied", "()Z", l)?),
            If(E),
        ]);
        if normalize {
            load(COLORS, c);
            scale(COLORS, l, c)?;
            c.extend([
                F32Div,
                LocalTee(ALPHA),
                F32Const(0.0f32.into()),
                F32Ne,
                If(E),
                F32Const(1.0f32.into()),
                LocalGet(ALPHA),
                F32Div,
                LocalSet(ALPHA),
                Else,
                F32Const(1.0f32.into()),
                LocalSet(ALPHA),
                End,
            ]);
        } else {
            c.extend([
                LocalGet(1),
                cast(floats),
                LocalGet(2),
                LocalGet(COLORS),
                I32Add,
                ArrayGet(floats),
                LocalSet(ALPHA),
            ]);
        }
        c.push(End);
        begin(I, N, c);
        if normalize {
            c.extend([LocalGet(2), cast(floats), LocalGet(3), LocalGet(I), I32Add]);
            load(I, c);
            scale(I, l, c)?;
            c.push(F32Div);
        } else {
            if !single {
                c.extend([LocalGet(3), cast(array), LocalGet(I)]);
            }
            c.extend([
                LocalGet(1),
                cast(floats),
                LocalGet(2),
                LocalGet(I),
                I32Add,
                ArrayGet(floats),
            ]);
        }
        if !normalize && ty < 4 {
            application_range(false, I, COLORS, l, c)?;
        }
        // ICC CIEXYZ uses unsigned 1.15 component values.
        let range = 65535.0f32 / 32768.0;
        c.extend([
            F32Const((if normalize { range } else { 1.0 / range }).into()),
            F32Const(1.0f32.into()),
            LocalGet(XYZ),
            LocalGet(I),
            LocalGet(COLORS),
            I32LtU,
            I32And,
            Select,
            F32Mul,
        ]);
        if !normalize {
            c.extend([
                LocalTee(9),
                F32Const(0.0f32.into()),
                F32Max,
                F32Const(1.0f32.into()),
                F32Min,
                LocalGet(9),
                LocalGet(XYZ),
                LocalGet(I),
                LocalGet(COLORS),
                I32LtU,
                I32And,
                Select,
            ]);
        }
        c.extend([
            LocalGet(ALPHA),
            F32Const(1.0f32.into()),
            LocalGet(I),
            LocalGet(COLORS),
            I32LtU,
            Select,
            F32Mul,
        ]);
        if normalize {
            if ty < 4 {
                application_range(true, I, COLORS, l, c)?;
            }
            c.push(ArraySet(floats));
        } else {
            if ty == 5 {
                c.push(F64PromoteF32);
            } else if ty != 4 {
                scale(I, l, c)?;
                c.extend([F32Mul, F32Const(0.5f32.into()), F32Add]);
                c.push(if ty == 3 {
                    I32TruncSatF32U
                } else {
                    I32TruncSatF32S
                });
            }
            if single {
                if ty != 3 {
                    c.extend([I32Const(if ty == 0 { 255 } else { 65535 }), I32And]);
                }
                c.push(Return);
            } else {
                c.push(ArraySet(array));
            }
        }
        end(I, c);
        if !single {
            c.extend([LocalGet(if normalize { 2 } else { 3 }), Return]);
        }
        c.push(End);
    }
    throw(UNSUPPORTED, l, c);
    let mut locals = vec![INT; if single { 4 } else { 3 }];
    locals.extend([ValType::F32, INT, ValType::F32, ValType::F32]);
    Ok(locals)
}
