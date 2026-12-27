//! Application-defined packed layouts. Image-backed layouts keep their
//! format tag, while explicit models store the actual masks or bit stride.
use super::*;
use crate::wasm::bytecode::{
    collections,
    desktop::image_op::{begin, end},
    documents::{cast, nonnull, throw},
    streams,
};
use W::*;
type Code = Vec<W<'static>>;
const INT: ValType = ValType::I32;
const E: BlockType = BlockType::Empty;
const BAD: Builtin = Builtin::IllegalArgumentException;
const RANGE: Builtin = Builtin::ArrayIndexOutOfBoundsException;
const FORMAT: Builtin = Builtin::Desktop(RasterFormatException);
const TYPE: u32 = model::CUSTOM;
const MASKS: u32 = bands::MAP;
const LINE: u32 = 6;
// Single-pixel fields
const SHIFTS: u32 = 7;
const SIZES: u32 = 8;
// Multi-pixel fields
const BITS: u32 = 7;
pub(super) const START: u32 = 8;
const WORD: u32 = 9;

fn check<T: Read + Seek>(error: Builtin, l: &mut Linker<T>, c: &mut Code) {
    c.push(If(E));
    throw(error, l, c);
    c.push(End);
}

pub(super) fn init<T: Read + Seek>(
    owner: Class,
    class: u32,
    full: bool,
    l: &mut Linker<T>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let multi = owner == MultiPixelPackedSampleModel;
    if !multi {
        nonnull(if full { 5 } else { 4 }, l, c);
    }
    c.extend([
        LocalGet(2),
        I32Const(0),
        I32LeS,
        LocalGet(3),
        I32Const(0),
        I32LeS,
        I32Or,
        LocalGet(2),
        I64ExtendI32S,
        LocalGet(3),
        I64ExtendI32S,
        I64Mul,
        I64Const(i32::MAX as i64),
        I64GeS,
        I32Or,
        LocalGet(1),
        I32Const(1),
        I32GtU,
        LocalGet(1),
        I32Const(3),
        I32Ne,
        I32And,
        I32Or,
    ]);
    check(BAD, l, c);
    for (slot, arg) in [(WIDTH, 2), (HEIGHT, 3), (TYPE, 1)] {
        write(class, slot, [LocalGet(arg)], c);
    }
    let word = [
        I32Const(32),
        I32Const(16),
        I32Const(8),
        LocalGet(1),
        Select,
        LocalGet(1),
        I32Const(3),
        I32Eq,
        Select,
    ];
    if multi {
        write(class, model::NUM_BANDS, [I32Const(1)], c);
        write(class, WORD, word, c);
        write(class, BITS, [LocalGet(4)], c);
        c.extend([LocalGet(4), I32Eqz]);
        check(Builtin::ArithmeticException, l, c);
        read(class, WORD, c);
        c.extend([LocalGet(4), I32RemS]);
        check(FORMAT, l, c);
        if full {
            write(class, LINE, [LocalGet(5)], c);
            write(class, START, [LocalGet(6)], c);
        } else {
            let mut stride = vec![LocalGet(2), LocalGet(4), I32Mul];
            round_up(class, &mut stride);
            write(class, LINE, stride, c);
        }
        return Ok(vec![]);
    }
    let source = if full { 5 } else { 4 };
    write(class, LINE, [LocalGet(if full { 4 } else { 2 })], c);
    let ints = l.classes.load("[I")?;
    const N: u32 = 6;
    const I: u32 = 7;
    const MASK: u32 = 8;
    const SHIFT: u32 = 9;
    const LIMIT: u32 = 10;
    c.extend([LocalGet(source), cast(ints), ArrayLen, LocalTee(N), I32Eqz]);
    check(BAD, l, c);
    write(class, model::NUM_BANDS, [LocalGet(N)], c);
    for field in [MASKS, SHIFTS, SIZES] {
        write(class, field, [LocalGet(N), ArrayNewDefault(ints)], c);
    }
    c.extend([I32Const(-1), I32Const(32)]);
    c.extend(word);
    c.extend([I32Sub, I32ShrU, LocalSet(LIMIT)]);
    begin(I, N, c);
    c.extend([
        LocalGet(source),
        cast(ints),
        LocalGet(I),
        ArrayGet(ints),
        LocalGet(LIMIT),
        I32And,
        LocalSet(MASK),
        LocalGet(MASK),
        I32Ctz,
        I32Const(31),
        I32And,
        LocalSet(SHIFT),
        LocalGet(MASK),
        LocalGet(SHIFT),
        I32ShrU,
        LocalGet(MASK),
        LocalGet(SHIFT),
        I32ShrU,
        I32Const(1),
        I32Add,
        I32And,
    ]);
    check(BAD, l, c);
    for (field, value) in [(MASKS, MASK), (SHIFTS, SHIFT), (SIZES, MASK)] {
        read(class, field, c);
        c.extend([cast(ints), LocalGet(I), LocalGet(value)]);
        if field == SIZES {
            c.push(I32Popcnt);
        }
        c.push(ArraySet(ints));
    }
    end(I, c);
    Ok(vec![INT; if full { 5 } else { 6 }])
}

fn round_up(class: u32, c: &mut Code) {
    read(class, WORD, c);
    c.extend([I32Add, I32Const(1), I32Sub]);
    read(class, WORD, c);
    c.push(I32DivS);
}

fn count(class: u32, ints: u32, c: &mut Code) {
    read(class, MASKS, c);
    c.extend([cast(ints), ArrayLen]);
}

fn indexed(class: u32, field: u32, ints: u32, i: u32, c: &mut Code) {
    read(class, field, c);
    c.extend([cast(ints), LocalGet(i), ArrayGet(ints)]);
}

pub(super) fn transfer_type(class: u32, c: &mut Code) {
    c.extend([I32Const(3), I32Const(1), I32Const(0)]);
    read(class, BITS, c);
    c.extend([I32Const(8), I32GtS, Select]);
    read(class, BITS, c);
    c.extend([I32Const(16), I32GtS, Select]);
}

pub(super) fn query<T: Read + Seek>(method: Method, l: &mut Linker<T>, c: &mut Code) -> Result<()> {
    use model::Op as M;
    if !matches!(
        method,
        Method::Bands
            | Method::DataElements
            | Method::DataType
            | Method::TransferType
            | Method::Model(
                M::SampleSize(_)
                    | M::SampleSizes
                    | M::Masks(_)
                    | M::BitOffset
                    | M::BitStride
                    | M::Stride(false)
                    | M::Offset(_, false)
            )
    ) {
        return Ok(());
    }
    let ints = l.classes.load("[I")?;
    for owner in [SinglePixelPackedSampleModel, MultiPixelPackedSampleModel] {
        let multi = owner == MultiPixelPackedSampleModel;
        let class = l.classes.load_builtin(Builtin::Desktop(owner));
        c.extend([
            LocalGet(0),
            RefTestNonNull(HeapType::Concrete(class)),
            If(E),
        ]);
        banded::explicit(class, c);
        match method {
            Method::Bands => read(class, model::NUM_BANDS, c),
            Method::DataElements => c.push(I32Const(1)),
            Method::TransferType if multi => transfer_type(class, c),
            Method::DataType | Method::TransferType => read(class, TYPE, c),
            Method::Model(M::Stride(false)) => read(class, LINE, c),
            Method::Model(M::SampleSize(_)) if !multi => {
                c.push(LocalGet(1));
                count(class, ints, c);
                c.push(I32GeU);
                check(RANGE, l, c);
                indexed(class, SIZES, ints, 1, c);
            }
            Method::Model(M::SampleSizes) if multi => {
                read(class, BITS, c);
                c.extend([I32Const(1), ArrayNew(ints)]);
            }
            Method::Model(M::SampleSizes | M::Masks(_)) if !multi => {
                read(
                    class,
                    match method {
                        Method::Model(M::Masks(true)) => MASKS,
                        Method::Model(M::Masks(false)) => SHIFTS,
                        _ => SIZES,
                    },
                    c,
                );
                count(class, ints, c);
                c.push(Call(static_call(
                    class,
                    Builtin::Streams(streams::Class::Arrays),
                    "copyOf",
                    "([II)[I",
                    l,
                )?));
            }
            Method::Model(M::SampleSize(_) | M::BitStride) if multi => read(class, BITS, c),
            Method::Model(M::Offset(_, false) | M::BitOffset) => {
                let bit = matches!(method, Method::Model(M::BitOffset));
                if !bit {
                    read(class, LINE, c);
                    c.extend([LocalGet(2), I32Mul]);
                }
                c.push(LocalGet(1));
                if multi {
                    read(class, BITS, c);
                    c.push(I32Mul);
                    read(class, START, c);
                    c.push(I32Add);
                    read(class, WORD, c);
                    c.push(if bit { I32RemS } else { I32DivS });
                }
                if !bit {
                    c.push(I32Add);
                }
            }
            _ => {
                c.extend([End, End]);
                continue;
            }
        }
        c.extend([Return, End, End]);
    }
    Ok(())
}

pub(super) fn sample<T: Read + Seek>(
    owner: Class,
    class: u32,
    shift: u32,
    mask: u32,
    l: &mut Linker<T>,
    c: &mut Code,
) -> Result<()> {
    banded::explicit(class, c);
    c.push(LocalGet(3));
    if owner == SinglePixelPackedSampleModel {
        let ints = l.classes.load("[I")?;
        count(class, ints, c);
        c.push(I32GeU);
        check(RANGE, l, c);
        indexed(class, SHIFTS, ints, 3, c);
        c.push(LocalSet(shift));
        indexed(class, MASKS, ints, 3, c);
        c.extend([LocalGet(shift), I32ShrU, LocalSet(mask)]);
    } else {
        check(RANGE, l, c);
        // Shift by zero for a full 32-bit pixel. Wasm masks shift counts to 5 bits.
        c.extend([I32Const(-1), I32Const(32)]);
        read(class, BITS, c);
        c.extend([I32Sub, I32ShrU, LocalSet(mask)]);
        read(class, WORD, c);
        read(class, START, c);
        c.push(LocalGet(1));
        read(class, BITS, c);
        c.extend([I32Mul, I32Add]);
        read(class, WORD, c);
        c.extend([I32Const(1), I32Sub, I32And, I32Sub]);
        read(class, BITS, c);
        c.extend([I32Sub, LocalSet(shift)]);
    }
    c.push(Else);
    Ok(())
}

pub(super) fn buffer<T: Read + Seek>(
    owner: Class,
    class: u32,
    l: &mut Linker<T>,
    c: &mut Code,
) -> Result<()> {
    banded::explicit(class, c);
    read(class, LINE, c);
    read(class, HEIGHT, c);
    if owner == MultiPixelPackedSampleModel {
        c.push(I32Mul);
        read(class, START, c);
        round_up(class, c);
    } else {
        c.extend([I32Const(1), I32Sub, I32Mul]);
        read(class, WIDTH, c);
    }
    c.extend([I32Add, LocalSet(2)]);
    for (ty, buf) in [
        (0, DataBufferByte),
        (1, DataBufferUShort),
        (3, DataBufferInt),
    ] {
        let (id, ctor) = collections::constructor(class, Builtin::Desktop(buf), "(I)V", l)?;
        read(class, TYPE, c);
        c.extend([
            I32Const(ty),
            I32Eq,
            If(E),
            StructNewDefault(id),
            LocalTee(3),
            LocalGet(2),
            Call(ctor),
            LocalGet(3),
            Return,
            End,
        ]);
    }
    c.push(End);
    Ok(())
}

pub(super) fn derive<T: Read + Seek>(
    owner: Class,
    class: u32,
    subset: bool,
    l: &mut Linker<T>,
    c: &mut Code,
) -> Result<()> {
    let multi = owner == MultiPixelPackedSampleModel;
    let ints = l.classes.load("[I")?;
    let result = if subset { 6 } else { 3 };
    banded::explicit(class, c);
    if subset {
        if multi {
            c.extend([
                LocalGet(1),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(1),
                cast(ints),
                ArrayLen,
                I32Const(1),
                I32Ne,
            ]);
            check(FORMAT, l, c);
            c.push(End);
        } else {
            nonnull(1, l, c);
            c.extend([LocalGet(1), cast(ints), ArrayLen, LocalTee(2)]);
            count(class, ints, c);
            c.push(I32GtU);
            check(FORMAT, l, c);
            c.extend([LocalGet(2), ArrayNewDefault(ints), LocalSet(6)]);
            begin(3, 2, c);
            c.extend([
                LocalGet(1),
                cast(ints),
                LocalGet(3),
                ArrayGet(ints),
                LocalTee(4),
            ]);
            count(class, ints, c);
            c.push(I32GeU);
            check(RANGE, l, c);
            c.extend([LocalGet(6), cast(ints), LocalGet(3)]);
            indexed(class, MASKS, ints, 4, c);
            c.push(ArraySet(ints));
            end(3, c);
            c.extend([LocalGet(6), LocalSet(1)]);
        }
    }
    let (id, ctor) = collections::constructor(
        class,
        Builtin::Desktop(owner),
        if multi { "(IIII)V" } else { "(IIII[I)V" },
        l,
    )?;
    c.extend([StructNewDefault(id), LocalTee(result)]);
    read(class, TYPE, c);
    if subset {
        read(class, WIDTH, c);
        read(class, HEIGHT, c);
    } else {
        c.extend([LocalGet(1), LocalGet(2)]);
    }
    if multi {
        read(class, BITS, c);
    } else if subset {
        read(class, LINE, c);
        c.push(LocalGet(1));
    } else {
        c.push(LocalGet(1));
        read(class, MASKS, c);
    }
    c.extend([Call(ctor), LocalGet(result), Return, End]);
    Ok(())
}

pub(super) fn hash(class: u32, c: &mut Code) {
    banded::explicit(class, c);
    read(class, WORD, c);
    read(class, BITS, c);
    c.extend([I32DivS, I32Const(24), I32Shl]);
    for (field, shift) in [(WORD, 16), (START, 8), (LINE, 0)] {
        read(class, field, c);
        c.extend([I32Const(shift), I32Shl, I32Xor]);
    }
    c.extend([Return, End]);
}
