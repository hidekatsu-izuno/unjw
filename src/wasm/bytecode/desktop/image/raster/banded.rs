//! A banded model addresses independent DataBuffer banks. Unlike a packed
//! image view, its bank indices and offsets come from application arrays.
use super::*;
use crate::wasm::bytecode::desktop::image_op::{begin, end};
use crate::wasm::bytecode::{
    collections,
    crypto::clone_array,
    documents::{cast, nonnull, throw},
    streams,
};
use W::*;
const TYPE: u32 = model::CUSTOM;
const BANKS: u32 = bands::MAP;
const OFFSETS: u32 = 6;
const STRIDE: u32 = 7;
const BANK_COUNT: u32 = 8;
pub(super) const SIZE: u32 = 9;
const PIXEL: u32 = 10;
// ComponentSampleModel hides SampleModel.numBands with a distinct field.
const COMPONENT_BANDS: u32 = 11;
mod component;
const INT: ValType = ValType::I32;
const E: BlockType = BlockType::Empty;
const OWNER: Builtin = Builtin::Desktop(BandedSampleModel);
const BAD: Builtin = Builtin::IllegalArgumentException;
const RANGE: Builtin = Builtin::ArrayIndexOutOfBoundsException;
type Code = Vec<W<'static>>;
#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Op {
    Init(bool),
    Component(Class, bool),
    Buffer,
    Subset,
    Compatible,
    Transfer(bool),
    Hash,
}

fn check<T: Read + Seek>(err: Builtin, l: &mut Linker<T>, c: &mut Code) {
    c.push(If(E));
    throw(err, l, c);
    c.push(End);
}
fn count(class: u32, c: &mut Code) {
    read(class, COMPONENT_BANDS, c);
}
fn at(class: u32, slot: u32, ints: u32, index: W<'static>, c: &mut Code) {
    read(class, slot, c);
    c.extend([cast(ints), index, ArrayGet(ints)]);
}

// SampleModel and ComponentSampleModel declare final layout queries.
// Dispatch here so a call through either base type sees the actual banks.
pub(super) fn inherited<T: Read + Seek>(
    method: Method,
    l: &mut Linker<T>,
    c: &mut Code,
) -> Result<()> {
    use model::Op as M;
    if !matches!(
        method,
        Method::Bands
            | Method::DataElements
            | Method::TransferType
            | Method::DataType
            | Method::Model(
                M::SampleSize(_)
                    | M::SampleSizes
                    | M::Offsets
                    | M::Banks
                    | M::Stride(_)
                    | M::Offset(ComponentSampleModel, _)
            )
    ) {
        return Ok(());
    }
    let class = l
        .classes
        .load_builtin(Builtin::Desktop(ComponentSampleModel));
    let ints = l.classes.load("[I")?;
    c.extend([
        LocalGet(0),
        RefTestNonNull(HeapType::Concrete(class)),
        If(E),
    ]);
    read(class, KIND, c);
    c.extend([I32Eqz, If(E)]);
    match method {
        Method::Bands | Method::DataElements => read(class, model::NUM_BANDS, c),
        Method::DataType | Method::TransferType => read(class, TYPE, c),
        Method::Model(M::SampleSize(_) | M::SampleSizes) => {
            read(class, TYPE, c);
            c.push(Call(static_call(
                class,
                Builtin::Desktop(DataBuffer),
                "getDataTypeSize",
                "(I)I",
                l,
            )?));
            if matches!(method, Method::Model(M::SampleSizes)) {
                count(class, c);
                c.push(ArrayNew(ints));
            }
        }
        Method::Model(M::Stride(true)) => read(class, PIXEL, c),
        Method::Model(M::Stride(false)) => read(class, STRIDE, c),
        Method::Model(M::Offsets | M::Banks) => {
            let slot = if matches!(method, Method::Model(M::Offsets)) { OFFSETS } else { BANKS };
            read(class, slot, c);
            read(class, slot, c);
            c.extend([cast(ints), ArrayLen]);
            c.push(Call(static_call(
                class,
                Builtin::Streams(streams::Class::Arrays),
                "copyOf",
                "([II)[I",
                l,
            )?));
        }
        Method::Model(M::Offset(_, band)) => {
            if band {
                c.push(LocalGet(3));
                read(class, OFFSETS, c);
                c.extend([cast(ints), ArrayLen, I32GeU]);
                check(RANGE, l, c);
            }
            read(class, STRIDE, c);
            c.extend([LocalGet(2), I32Mul, LocalGet(1)]);
            read(class, PIXEL, c);
            c.extend([I32Mul, I32Add]);
            at(
                class,
                OFFSETS,
                ints,
                if band { LocalGet(3) } else { I32Const(0) },
                c,
            );
            c.push(I32Add);
        }
        _ => unreachable!(),
    }
    c.extend([Return, End, End]);
    Ok(())
}

pub(super) fn emit<T: Read + Seek>(
    op: Op,
    class: u32,
    l: &mut Linker<T>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let ints = l.classes.load("[I")?;
    match op {
        Op::Component(owner, full) => return component::init(class, owner, full, ints, l, c),
        Op::Init(full) => return init(class, full, ints, l, c),
        Op::Transfer(write) => return transfer(class, write, l, c),
        Op::Compatible | Op::Subset => {
            return derive(
                BandedSampleModel,
                class,
                matches!(op, Op::Subset),
                ints,
                l,
                c,
            );
        }
        Op::Hash => {
            hash(class, ints, c);
        }
        Op::Buffer => return buffer(class, 1, l, c),
    }
    Ok(vec![])
}
pub(super) fn buffer<T: Read + Seek>(
    class: u32,
    slot: u32,
    l: &mut Linker<T>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    for (i, owner) in [
        DataBufferByte,
        DataBufferUShort,
        DataBufferShort,
        DataBufferInt,
        DataBufferFloat,
        DataBufferDouble,
    ]
    .into_iter()
    .enumerate()
    {
        let (ty, ctor) = collections::constructor(class, Builtin::Desktop(owner), "(II)V", l)?;
        read(class, TYPE, c);
        c.extend([
            I32Const(i as i32),
            I32Eq,
            If(E),
            StructNewDefault(ty),
            LocalTee(slot),
        ]);
        read(class, SIZE, c);
        read(class, BANK_COUNT, c);
        c.extend([Call(ctor), LocalGet(slot), Return, End]);
    }
    throw(BAD, l, c);
    Ok(vec![PAYLOAD])
}

const FULL: &str = "(IIII[I[I)V";
fn init<T: Read + Seek>(
    class: u32,
    full: bool,
    ints: u32,
    l: &mut Linker<T>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    if !full {
        c.extend([LocalGet(4), I32Const(0), I32LeS]);
        check(BAD, l, c);
        c.extend([LocalGet(4), ArrayNewDefault(ints), LocalSet(5)]);
        begin(6, 4, c);
        c.extend([
            LocalGet(5),
            cast(ints),
            LocalGet(6),
            LocalGet(6),
            ArraySet(ints),
        ]);
        end(6, c);
        let (_, ctor) = collections::constructor(class, OWNER, FULL, l)?;
        c.extend([
            LocalGet(0),
            LocalGet(1),
            LocalGet(2),
            LocalGet(3),
            LocalGet(2),
            LocalGet(5),
            LocalGet(4),
            ArrayNewDefault(ints),
            Call(ctor),
        ]);
        return Ok(vec![PAYLOAD, INT]);
    }
    const N: u32 = 7;
    const I: u32 = 8;
    const NUM: u32 = 9;
    const MAX: u32 = 10;
    const VALUE: u32 = 11;
    const COPY: u32 = 12;
    nonnull(5, l, c);
    nonnull(6, l, c);
    for slot in [2, 3] {
        c.extend([LocalGet(slot), I32Const(0), I32LeS]);
        check(BAD, l, c);
    }
    c.extend([
        LocalGet(1),
        I32Const(5),
        I32GtU,
        LocalGet(4),
        I32Const(i32::MAX),
        LocalGet(3),
        I32DivU,
        I32GtU,
        I32Or,
        LocalGet(2),
        I32Const(i32::MAX - 1),
        LocalGet(3),
        I32DivU,
        I32GtU,
        I32Or,
        LocalGet(5),
        cast(ints),
        ArrayLen,
        LocalTee(N),
        I32Eqz,
        I32Or,
        LocalGet(6),
        cast(ints),
        ArrayLen,
        LocalGet(N),
        I32Ne,
        I32Or,
    ]);
    check(BAD, l, c);
    c.extend([I32Const(-1), LocalSet(MAX)]);
    begin(I, N, c);
    c.extend([
        LocalGet(5),
        cast(ints),
        LocalGet(I),
        ArrayGet(ints),
        LocalTee(VALUE),
        I32Const(0),
        I32LtS,
    ]);
    check(BAD, l, c);
    c.extend([
        LocalGet(VALUE),
        LocalGet(NUM),
        I32GeS,
        If(E),
        LocalGet(VALUE),
        I32Const(1),
        I32Add,
        LocalSet(NUM),
        End,
        LocalGet(6),
        cast(ints),
        LocalGet(I),
        ArrayGet(ints),
        LocalTee(VALUE),
        LocalGet(MAX),
        I32GtS,
        If(E),
        LocalGet(VALUE),
        LocalSet(MAX),
        End,
    ]);
    end(I, c);
    // Validate the last address without overflowing a signed Java int.
    c.extend([
        LocalGet(MAX),
        I32Const(i32::MAX),
        LocalGet(2),
        I32Sub,
        LocalGet(3),
        I32Const(1),
        I32Sub,
        LocalGet(4),
        I32Mul,
        I32Sub,
        LocalTee(I),
        I32GtU,
        LocalGet(I),
        I32Const(0),
        I32LtS,
        I32Or,
    ]);
    check(BAD, l, c);
    for (slot, arg) in [
        (WIDTH, 2),
        (HEIGHT, 3),
        (TYPE, 1),
        (STRIDE, 4),
        (BANK_COUNT, NUM),
        (model::NUM_BANDS, N),
        (COMPONENT_BANDS, N),
    ] {
        write(class, slot, [LocalGet(arg)], c);
    }
    write(class, PIXEL, [I32Const(1)], c);
    // A single bank sizes its planes through the final offset. Multiple
    // banks allocate the same size using the largest offset across banks.
    write(
        class,
        SIZE,
        [
            LocalGet(3),
            LocalGet(4),
            I32Mul,
            LocalGet(VALUE),
            LocalGet(MAX),
            LocalGet(NUM),
            I32Const(1),
            I32Eq,
            Select,
            I32Add,
        ],
        c,
    );
    for (slot, arg) in [(BANKS, 5), (OFFSETS, 6)] {
        clone_array(ints, arg, COPY, N, false, c);
        write(class, slot, [LocalGet(COPY)], c);
    }
    Ok(vec![INT, INT, INT, INT, INT, PAYLOAD])
}

pub(super) fn derive<T: Read + Seek>(
    owner: Class,
    class: u32,
    subset: bool,
    ints: u32,
    l: &mut Linker<T>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let banded = owner == BandedSampleModel;
    let interleaved = owner == PixelInterleavedSampleModel;
    if !banded {
        explicit(class, c);
    }
    if subset {
        nonnull(1, l, c);
        c.extend([LocalGet(1), cast(ints), ArrayLen, LocalSet(N)]);
        if !interleaved {
            c.push(LocalGet(N));
            count(class, c);
            c.push(I32GtU);
            check(Builtin::Desktop(RasterFormatException), l, c);
        }
    } else {
        count(class, c);
        c.push(LocalSet(N));
    }
    c.extend([LocalGet(N), ArrayNewDefault(ints), LocalSet(NEW_OFFSETS)]);
    if subset {
        c.extend([LocalGet(N), ArrayNewDefault(ints), LocalSet(NEW_BANKS)]);
        begin(I, N, c);
        c.extend([
            LocalGet(1),
            cast(ints),
            LocalGet(I),
            ArrayGet(ints),
            LocalTee(INDEX),
        ]);
        count(class, c);
        c.push(I32GeU);
        check(RANGE, l, c);
        for (src, dst) in [(BANKS, NEW_BANKS), (OFFSETS, NEW_OFFSETS)] {
            c.extend([LocalGet(dst), cast(ints), LocalGet(I)]);
            at(class, src, ints, LocalGet(INDEX), c);
            c.push(ArraySet(ints));
        }
        end(I, c);
    } else {
        read(class, BANKS, c);
        c.push(LocalSet(NEW_BANKS));
        if banded {
            c.extend([LocalGet(1), LocalGet(2), I32Mul, LocalSet(STEP)]);
            read(class, BANK_COUNT, c);
            c.extend([I32Const(1), I32Eq, If(E)]);
        } else {
            component::compatible(class, interleaved, ints, c);
            c.extend([LocalGet(STEP), I32Const(-1), I32Eq, If(E)]);
            begin(I, N, c);
            c.extend([LocalGet(NEW_OFFSETS), cast(ints), LocalGet(I)]);
            at(class, OFFSETS, ints, LocalGet(I), c);
            c.extend([LocalGet(MIN), I32Sub, ArraySet(ints)]);
            end(I, c);
            c.push(Else);
        }
        c.extend([LocalGet(N), ArrayNewDefault(ints), LocalSet(MAP)]);
        begin(I, N, c);
        c.extend([
            LocalGet(MAP),
            cast(ints),
            LocalGet(I),
            LocalGet(I),
            ArraySet(ints),
        ]);
        end(I, c);
        // Select the next plane in increasing original offset order,
        // preserving the JDK's tie handling for overlapping planes.
        begin(I, N, c);
        c.extend([
            LocalGet(I),
            LocalSet(INDEX),
            LocalGet(I),
            LocalSet(J),
            Block(E),
            Loop(E),
            LocalGet(J),
            I32Const(1),
            I32Add,
            LocalTee(J),
            LocalGet(N),
            I32GeU,
            BrIf(1),
        ]);
        for pos in [INDEX, J] {
            read(class, OFFSETS, c);
            c.extend([
                cast(ints),
                LocalGet(MAP),
                cast(ints),
                LocalGet(pos),
                ArrayGet(ints),
                ArrayGet(ints),
            ]);
        }
        c.extend([
            I32GtS,
            If(E),
            LocalGet(J),
            LocalSet(INDEX),
            End,
            Br(0),
            End,
            End,
            LocalGet(NEW_OFFSETS),
            cast(ints),
            LocalGet(MAP),
            cast(ints),
            LocalGet(INDEX),
            ArrayGet(ints),
            LocalGet(I),
            LocalGet(STEP),
            I32Mul,
            ArraySet(ints),
            LocalGet(MAP),
            cast(ints),
            LocalGet(INDEX),
            LocalGet(MAP),
            cast(ints),
            LocalGet(I),
            ArrayGet(ints),
            ArraySet(ints),
        ]);
        end(I, c);
        c.push(End);
    }
    let desc = if banded {
        FULL
    } else if interleaved {
        "(IIIII[I)V"
    } else {
        "(IIIII[I[I)V"
    };
    let (ty, ctor) = collections::constructor(class, Builtin::Desktop(owner), desc, l)?;
    c.extend([StructNewDefault(ty), LocalTee(RESULT)]);
    read(class, TYPE, c);
    if subset {
        read(class, WIDTH, c);
        read(class, HEIGHT, c);
        if !banded {
            read(class, PIXEL, c);
        }
        read(class, STRIDE, c);
    } else {
        c.extend([LocalGet(1), LocalGet(2)]);
        if banded {
            c.push(LocalGet(1));
        } else {
            c.extend([LocalGet(P), LocalGet(L)]);
        }
    }
    if !interleaved {
        c.push(LocalGet(NEW_BANKS));
    }
    c.extend([LocalGet(NEW_OFFSETS), Call(ctor), LocalGet(RESULT)]);
    if !banded {
        c.extend([Return, End]);
    }
    let mut locals = vec![
        INT;
        if !banded {
            4
        } else if subset {
            9
        } else {
            8
        }
    ];
    locals.extend([PAYLOAD; 4]);
    locals.extend([INT; 5]);
    Ok(locals)
}

pub(super) fn transfer<T: Read + Seek>(
    class: u32,
    store: bool,
    l: &mut Linker<T>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    const N: u32 = 5;
    const BAND: u32 = 6;
    samples::bounds(class, false, l, c);
    let multi = class
        == l.classes
            .load_builtin(Builtin::Desktop(MultiPixelPackedSampleModel));
    // Transfer arrays follow getNumDataElements(), which uses the
    // SampleModel field even if a subclass modified the hidden field.
    read(class, model::NUM_BANDS, c);
    c.push(LocalSet(N));
    for (ty, descriptor) in ["[B", "[S", "[S", "[I", "[F", "[D"].into_iter().enumerate() {
        let array = l.classes.load(descriptor)?;
        let sample = match ty {
            4 => pixel::Samples::Float,
            5 => pixel::Samples::Double,
            _ => pixel::Samples::Int,
        };
        if multi {
            if !matches!(ty, 0 | 1 | 3) {
                continue;
            }
            packed::transfer_type(class, c);
        } else {
            read(class, TYPE, c);
        }
        c.extend([I32Const(ty as i32), I32Eq, If(E)]);
        if store {
            nonnull(3, l, c);
        } else {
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
        c.push(LocalGet(3));
        l.checked_cast(array, 3, c);
        c.push(Drop);
        begin(BAND, N, c);
        c.extend([LocalGet(BAND), LocalGet(3), cast(array), ArrayLen, I32GeU]);
        check(RANGE, l, c);
        let cell = [LocalGet(3), cast(array), LocalGet(BAND)];
        if !store {
            c.extend(cell.clone());
        }
        c.extend([LocalGet(0), LocalGet(1), LocalGet(2), LocalGet(BAND)]);
        if store {
            c.extend(cell);
            c.push(match ty {
                0 | 1 => ArrayGetU(array),
                2 => ArrayGetS(array),
                _ => ArrayGet(array),
            });
        }
        c.extend([LocalGet(4), Call(samples::method(sample, store, l)?)]);
        if !store {
            c.push(ArraySet(array));
        }
        end(BAND, c);
        c.push(End);
    }
    if !store {
        c.push(LocalGet(3));
    }
    Ok(vec![INT; 2])
}

pub(super) fn explicit(class: u32, c: &mut Code) {
    read(class, KIND, c);
    c.extend([I32Eqz, If(E)]);
}
// ComponentSampleModel.equals accepts both banded and interleaved layouts.
pub(super) fn hash(class: u32, ints: u32, c: &mut Code) {
    // The component hash shifts eight bits per field. The last
    // bank, bank count, scanline and pixel strides survive.
    read(class, BANKS, c);
    c.push(cast(ints));
    count(class, c);
    c.extend([I32Const(1), I32Sub, ArrayGet(ints), I32Const(24), I32Shl]);
    for (slot, shift) in [(BANK_COUNT, 16), (STRIDE, 8)] {
        read(class, slot, c);
        c.extend([I32Const(shift), I32Shl, I32Xor]);
    }
    read(class, PIXEL, c);
    c.push(I32Xor);
}

// Component methods reserve locals 2..6 for image-derived models.
const N: u32 = 7;
const I: u32 = 8;
const INDEX: u32 = 9;
const J: u32 = 10;
const NEW_BANKS: u32 = 11;
const NEW_OFFSETS: u32 = 12;
const MAP: u32 = 13;
const RESULT: u32 = 14;
const P: u32 = 15;
const L: u32 = 16;
const STEP: u32 = 17;
const MIN: u32 = 18;
const MAX: u32 = 19;
