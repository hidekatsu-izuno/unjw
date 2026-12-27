//! Constructor state for application-defined ColorModel subclasses.
//! Predefined models have nonzero format tags and use the format tables.
use super::*;
use crate::wasm::bytecode::{
    collections,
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
pub(super) const PIXEL_BITS: u32 = 1;
pub(super) const TRANSFER: u32 = 2;
pub(in crate::wasm::bytecode::desktop::image) const SPACE: u32 = 3;
pub(super) const SIZES: u32 = 4;
const MASKS: u32 = 5;
// Low bits hold alpha and premultiplication, then transparency and color count.
pub(in crate::wasm::bytecode::desktop::image) const FLAGS: u32 = 6;
pub(in crate::wasm::bytecode::desktop) fn defaults(c: &mut Code) {
    c.extend([
        I32Const(0),
        I32Const(0),
        RefNull(NULL_REF),
        RefNull(NULL_REF),
        RefNull(NULL_REF),
        I32Const(0),
    ]);
}
#[derive(Clone, Copy, PartialEq)]
pub(in crate::wasm::bytecode) enum Init {
    Simple,
    Full,
    Masks,
    Rgb,
}
fn reject<R: Read + Seek>(err: Builtin, l: &mut Linker<R>, c: &mut Code) {
    c.push(If(E));
    throw(err, l, c);
    c.push(End);
}

pub(super) fn initialize<R: Read + Seek>(
    class: u32,
    mode: Init,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    if mode == Init::Simple {
        c.extend([LocalGet(1), I32Const(1), I32LtS]);
        reject(BAD, l, c);
        write(class, PIXEL_BITS, [LocalGet(1)], c);
        write(
            class,
            TRANSFER,
            [
                I32Const(0),
                I32Const(1),
                I32Const(3),
                I32Const(32),
                LocalGet(1),
                I32Const(32),
                I32LeS,
                Select,
                LocalGet(1),
                I32Const(16),
                I32LeS,
                Select,
                LocalGet(1),
                I32Const(8),
                I32LeS,
                Select,
            ],
            c,
        );
        write(
            class,
            SPACE,
            [
                I32Const(1000),
                Call(static_call(
                    class,
                    color_space::SPACE,
                    "getInstance",
                    color_space::LOOKUP,
                    l,
                )?),
            ],
            c,
        );
        write(class, FLAGS, [I32Const((3 << 4) | (3 << 2) | 1)], c);
        return Ok(vec![]);
    }
    let ints = l.classes.load("[I")?;
    let packed = mode != Init::Full;
    let (bits, space, alpha, pre, trans, transfer) = match mode {
        Init::Full => (1, 3, 4, 5, 6, 7),
        Init::Masks => (2, 1, 4, 5, 6, 7),
        Init::Rgb => (2, 1, 6, 7, 8, 9),
        _ => unreachable!(),
    };
    const SOURCE: u32 = 10;
    const COLORS: u32 = 11;
    const N: u32 = 12;
    const LEN: u32 = 13;
    const I: u32 = 14;
    const VALUE: u32 = 15;
    const SHIFTED: u32 = 16;
    const ANY: u32 = 18;
    const ALPHA: u32 = 17;
    nonnull(space, l, c);
    if mode == Init::Rgb {
        c.extend([
            LocalGet(space),
            Call(virtual_call(color_space::SPACE, "getType", "()I", l)?),
            I32Const(5),
            I32Ne,
        ]);
        reject(BAD, l, c);
        c.extend([
            LocalGet(3),
            LocalGet(4),
            LocalGet(5),
            ArrayNewFixed {
                array_type_index: ints,
                array_size: 3,
            },
            LocalSet(SOURCE),
        ]);
    } else {
        c.extend([LocalGet(if packed { 3 } else { 2 }), LocalSet(SOURCE)]);
        nonnull(SOURCE, l, c);
    }
    c.extend([
        LocalGet(alpha),
        I32Eqz,
        I32Eqz,
        LocalSet(ALPHA),
        LocalGet(space),
        Call(virtual_call(
            color_space::SPACE,
            "getNumComponents",
            "()I",
            l,
        )?),
        LocalTee(COLORS),
        LocalGet(ALPHA),
        I32Add,
        LocalSet(N),
        LocalGet(SOURCE),
        cast(ints),
        ArrayLen,
        LocalTee(LEN),
        LocalGet(if packed { COLORS } else { N }),
        I32LtS,
        LocalGet(trans),
        I32Const(1),
        I32Sub,
        I32Const(2),
        I32GtU,
        I32Or,
        LocalGet(bits),
        I32Const(1),
        I32LtS,
        I32Or,
        // DataBuffer's concrete transfer types run from BYTE to DOUBLE.
        LocalGet(transfer),
        I32Const(5),
        I32GtU,
        I32Or,
    ]);
    reject(BAD, l, c);
    if mode == Init::Masks {
        c.extend([LocalGet(bits), I32Const(32), I32GtS]);
        reject(BAD, l, c);
    }
    write(class, PIXEL_BITS, [LocalGet(bits)], c);
    write(class, TRANSFER, [LocalGet(transfer)], c);
    write(class, SPACE, [LocalGet(space)], c);
    write(class, SIZES, [LocalGet(N), ArrayNewDefault(ints)], c);
    if packed {
        write(class, MASKS, [LocalGet(N), ArrayNewDefault(ints)], c);
        c.extend([LocalGet(N), LocalSet(LEN)]);
    }
    begin(I, LEN, c);
    if packed {
        c.extend([
            LocalGet(I),
            LocalGet(COLORS),
            I32Eq,
            If(BlockType::Result(INT)),
            LocalGet(alpha),
            Else,
        ]);
    }
    c.extend([LocalGet(SOURCE), cast(ints), LocalGet(I), ArrayGet(ints)]);
    if packed {
        c.extend([
            End,
            LocalSet(VALUE),
            LocalGet(VALUE),
            LocalGet(VALUE),
            I32Ctz,
            I32ShrU,
            LocalTee(SHIFTED),
            LocalGet(SHIFTED),
            I32Const(1),
            I32Add,
            I32And,
            I32Const(32),
            LocalGet(VALUE),
            I32Clz,
            I32Sub,
            LocalGet(bits),
            I32GtS,
            I32Or,
        ]);
        reject(BAD, l, c);
        read(class, MASKS, c);
        c.extend([
            cast(ints),
            LocalGet(I),
            LocalGet(VALUE),
            ArraySet(ints),
            LocalGet(VALUE),
            I32Popcnt,
        ]);
    }
    c.extend([LocalTee(VALUE), I32Const(0), I32LtS]);
    reject(BAD, l, c);
    c.extend([
        LocalGet(VALUE),
        LocalGet(ANY),
        I32Or,
        LocalSet(ANY),
        LocalGet(I),
        LocalGet(N),
        I32LtS,
        If(E),
    ]);
    read(class, SIZES, c);
    c.extend([
        cast(ints),
        LocalGet(I),
        LocalGet(VALUE),
        ArraySet(ints),
        End,
    ]);
    end(I, c);
    c.extend([LocalGet(ANY), I32Eqz]);
    reject(BAD, l, c);
    if packed {
        c.extend([
            LocalGet(alpha),
            I32Popcnt,
            I32Const(1),
            I32Eq,
            If(E),
            I32Const(2),
            LocalSet(trans),
            End,
        ]);
    }
    write(
        class,
        FLAGS,
        [
            LocalGet(COLORS),
            I32Const(4),
            I32Shl,
            LocalGet(ALPHA),
            If(BlockType::Result(INT)),
            LocalGet(trans),
            I32Const(2),
            I32Shl,
            LocalGet(pre),
            I32Const(1),
            I32Shl,
            I32Or,
            I32Const(1),
            I32Or,
            Else,
            I32Const(4),
            End,
            I32Or,
        ],
        c,
    );
    let mut locals = vec![INT; (9 - transfer) as usize];
    locals.push(PAYLOAD);
    locals.extend([INT; 8]);
    Ok(locals)
}

pub(super) fn custom<R: Read + Seek>(
    op: Method,
    class: u32,
    owner: Class,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    use Method::*;
    if !matches!(owner, ColorModel | PackedColorModel) {
        return Ok(());
    }
    if matches!(op, Convert(components::Op::Scale(_))) {
        read(class, FORMAT, c);
        c.push(I32Eqz);
        read(class, SIZES, c);
        c.extend([RefIsNull, I32And]);
        reject(UNSUPPORTED, l, c);
        return Ok(());
    }
    let ints = l.classes.load("[I")?;
    let mut body = vec![];
    let b = &mut body;
    match op {
        Size => read(class, PIXEL_BITS, b),
        Transfer => read(class, TRANSFER, b),
        Space => read(class, SPACE, b),
        Alpha | Premultiplied | Transparency | Components(_) => {
            read(class, FLAGS, b);
            let shift = match op {
                Alpha => 0,
                Premultiplied => 1,
                Transparency => 2,
                _ => 4,
            };
            b.extend([I32Const(shift), I32ShrU]);
            if matches!(op, Components(false)) {
                read(class, FLAGS, b);
                b.extend([I32Const(1), I32And, I32Add]);
            } else if shift < 4 {
                b.extend([I32Const(if shift == 2 { 3 } else { 1 }), I32And]);
            }
        }
        Masks | ComponentSizes(false) => {
            let slot = if matches!(op, Masks) { MASKS } else { SIZES };
            read(class, slot, b);
            b.extend([RefIsNull, If(E), RefNull(NULL_REF), Return, End]);
            read(class, slot, b);
            b.extend([
                cast(ints),
                ArrayLen,
                LocalTee(1),
                ArrayNewDefault(ints),
                LocalTee(2),
                cast(ints),
                I32Const(0),
            ]);
            read(class, slot, b);
            b.extend([
                cast(ints),
                I32Const(0),
                LocalGet(1),
                ArrayCopy {
                    array_type_index_dst: ints,
                    array_type_index_src: ints,
                },
                LocalGet(2),
            ]);
        }
        Mask(None) | ComponentSizes(true) => {
            let slot = if matches!(op, Mask(_)) { MASKS } else { SIZES };
            read(class, slot, b);
            b.push(RefIsNull);
            reject(Builtin::NullPointerException, l, b);
            b.push(LocalGet(1));
            read(class, slot, b);
            b.extend([cast(ints), ArrayLen, I32GeU]);
            reject(RANGE, l, b);
            read(class, slot, b);
            b.extend([cast(ints), LocalGet(1), ArrayGet(ints)]);
        }
        CreateCompatible(false) if owner == PackedColorModel => {
            let (id, init) = collections::constructor(
                class,
                Builtin::Desktop(SinglePixelPackedSampleModel),
                "(III[I)V",
                l,
            )?;
            b.extend([StructNewDefault(id), LocalTee(4)]);
            read(class, TRANSFER, b);
            b.extend([LocalGet(1), LocalGet(2)]);
            read(class, MASKS, b);
            b.extend([Call(init), LocalGet(4)]);
        }
        Rgb(object) => {
            let desc = if object {
                "(Ljava/lang/Object;)I"
            } else {
                "(I)I"
            };
            for (name, shift) in [
                ("getAlpha", 24),
                ("getRed", 16),
                ("getGreen", 8),
                ("getBlue", 0),
            ] {
                b.extend([
                    LocalGet(0),
                    LocalGet(1),
                    Call(virtual_call(CM, name, desc, l)?),
                    I32Const(shift),
                    I32Shl,
                ]);
                if shift != 24 {
                    b.push(I32Or);
                }
            }
        }
        Channel(shift, true) => {
            let name = match shift {
                24 => "getAlpha",
                16 => "getRed",
                8 => "getGreen",
                _ => "getBlue",
            };
            for (ty, desc) in [(0, "[B"), (1, "[S"), (3, "[I")] {
                let array = l.classes.load(desc)?;
                read(class, TRANSFER, b);
                b.extend([I32Const(ty), I32Eq, If(E)]);
                nonnull(1, l, b);
                b.push(LocalGet(1));
                l.checked_cast(array, 1, b);
                b.extend([cast(array), ArrayLen, I32Eqz]);
                reject(RANGE, l, b);
                b.extend([LocalGet(1), cast(array), ArrayLen, I32Const(1), I32Ne]);
                reject(UNSUPPORTED, l, b);
                b.extend([
                    LocalGet(0),
                    LocalGet(1),
                    cast(array),
                    I32Const(0),
                    if ty == 3 {
                        ArrayGet(array)
                    } else {
                        ArrayGetU(array)
                    },
                    Call(virtual_call(CM, name, "(I)I", l)?),
                    Return,
                    End,
                ]);
            }
            throw(UNSUPPORTED, l, b);
        }
        _ => return Ok(()),
    }
    read(class, FORMAT, c);
    c.push(I32Eqz);
    if matches!(
        op,
        Size | Transfer
            | Space
            | Alpha
            | Premultiplied
            | Transparency
            | Components(_)
            | ComponentSizes(_)
    ) {
        read(class, FORMAT, c);
        c.extend([I32Const(component::CUSTOM), I32Eq, I32Or]);
    }
    c.push(If(E));
    c.extend(body);
    c.extend([Return, End]);
    Ok(())
}
