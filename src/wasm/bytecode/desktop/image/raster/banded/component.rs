//! Explicit component layouts use element offsets, independent of image formats.
use super::*;

pub(super) fn init<T: Read + Seek>(
    class: u32,
    owner: Class,
    full: bool,
    ints: u32,
    l: &mut Linker<T>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    const N: u32 = 8;
    const I: u32 = 9;
    const MIN: u32 = 10;
    const MAX: u32 = 11;
    const NUM: u32 = 12;
    const VALUE: u32 = 13;
    const COPY: u32 = 14;
    nonnull(6, l, c);
    if full {
        nonnull(7, l, c);
    } else {
        c.extend([
            LocalGet(6),
            LocalGet(6),
            cast(ints),
            ArrayLen,
            ArrayNewDefault(ints),
            LocalSet(6),
            LocalSet(7),
        ]);
    }
    for dim in [2, 3] {
        c.extend([LocalGet(dim), I32Const(0), I32LeS]);
        check(BAD, l, c);
        c.extend([
            LocalGet(dim + 2),
            I32Const(i32::MAX),
            LocalGet(dim),
            I32DivU,
            I32GtU,
        ]);
        check(BAD, l, c);
    }
    c.extend([
        LocalGet(1),
        I32Const(5),
        I32GtU,
        LocalGet(2),
        I32Const(i32::MAX - 1),
        LocalGet(3),
        I32DivU,
        I32GtU,
        I32Or,
        LocalGet(6),
        cast(ints),
        ArrayLen,
        LocalTee(N),
        I32Eqz,
        I32Or,
        LocalGet(7),
        cast(ints),
        ArrayLen,
        LocalGet(N),
        I32Ne,
        I32Or,
    ]);
    check(BAD, l, c);
    c.extend([
        I32Const(i32::MAX),
        LocalSet(MIN),
        I32Const(-1),
        LocalSet(MAX),
    ]);
    begin(I, N, c);
    c.extend([
        LocalGet(6),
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
        LocalGet(7),
        cast(ints),
        LocalGet(I),
        ArrayGet(ints),
        LocalSet(VALUE),
    ]);
    extrema(VALUE, MIN, MAX, c);
    end(I, c);
    // The products fit individually but the final address can overflow.
    c.extend([
        LocalGet(MAX),
        I32Const(0),
        I32LtS,
        LocalGet(MAX),
        I64ExtendI32S,
        I64Const(1),
        I64Add,
    ]);
    for dim in [2, 3] {
        c.extend([
            LocalGet(dim),
            I32Const(1),
            I32Sub,
            LocalGet(dim + 2),
            I32Mul,
            I64ExtendI32S,
            I64Add,
        ]);
    }
    c.extend([I64Const(i32::MAX as i64), I64GtS, I32Or]);
    check(BAD, l, c);
    if owner == PixelInterleavedSampleModel {
        for stride in [4, 5] {
            c.extend([
                LocalGet(MAX),
                LocalGet(MIN),
                I32Sub,
                LocalGet(stride),
                I32GtS,
            ]);
            check(BAD, l, c);
        }
        c.extend([LocalGet(4), LocalGet(2), I32Mul, LocalGet(5), I32GtS]);
        check(BAD, l, c);
    }
    for (slot, arg) in [
        (WIDTH, 2),
        (HEIGHT, 3),
        (TYPE, 1),
        (PIXEL, 4),
        (STRIDE, 5),
        (BANK_COUNT, NUM),
        (model::NUM_BANDS, N),
        (COMPONENT_BANDS, N),
    ] {
        write(class, slot, [LocalGet(arg)], c);
    }
    write(
        class,
        SIZE,
        [
            LocalGet(MAX),
            I32Const(1),
            I32Add,
            LocalGet(2),
            I32Const(1),
            I32Sub,
            LocalGet(4),
            I32Mul,
            I32Add,
            LocalGet(3),
            I32Const(1),
            I32Sub,
            LocalGet(5),
            I32Mul,
            I32Add,
        ],
        c,
    );
    for (slot, arg) in [(BANKS, 6), (OFFSETS, 7)] {
        clone_array(ints, arg, COPY, N, false, c);
        write(class, slot, [LocalGet(COPY)], c);
    }
    let mut locals = vec![PAYLOAD; usize::from(!full)];
    locals.extend([INT; 6]);
    locals.push(PAYLOAD);
    Ok(locals)
}

fn extrema(value: u32, min: u32, max: u32, c: &mut Code) {
    for (slot, cmp) in [(min, I32LtS), (max, I32GtS)] {
        c.extend([
            LocalGet(value),
            LocalGet(slot),
            cmp,
            If(E),
            LocalGet(value),
            LocalSet(slot),
            End,
        ]);
    }
}

// A compatible model preserves the ordering of pixel, line and band
// strides. The same calculation applies to transposed storage.
pub(super) fn compatible(class: u32, interleaved: bool, ints: u32, c: &mut Code) {
    c.extend([
        I32Const(i32::MAX),
        LocalSet(MIN),
        I32Const(-1),
        LocalSet(MAX),
        I32Const(-1),
        LocalSet(STEP),
    ]);
    begin(I, N, c);
    at(class, OFFSETS, ints, LocalGet(I), c);
    c.push(LocalSet(INDEX));
    extrema(INDEX, MIN, MAX, c);
    end(I, c);
    read(class, PIXEL, c);
    c.push(LocalSet(P));
    if interleaved {
        c.extend([
            LocalGet(P),
            LocalGet(1),
            I32Mul,
            LocalSet(L),
            LocalGet(MIN),
            I32Const(0),
            I32LtS,
            If(E),
            I32Const(0),
            LocalSet(MIN),
            End,
        ]);
        return;
    }
    read(class, STRIDE, c);
    c.extend([
        LocalSet(L),
        LocalGet(MAX),
        LocalGet(MIN),
        I32Sub,
        LocalSet(MAX),
        LocalGet(MAX),
        I32Const(0),
        I32LtS,
        If(E),
        I32Const(0),
        LocalGet(MAX),
        I32Sub,
        LocalSet(MAX),
        End,
        LocalGet(P),
        LocalGet(L),
        I32GtS,
        If(E),
    ]);
    for (fast, slow, width, height) in [(L, P, 2, 1), (P, L, 1, 2)] {
        if fast == P {
            c.push(Else);
        }
        c.extend([LocalGet(fast), LocalGet(MAX), I32GtS, If(E)]);
        // Interleaved pixels may have padding after the final band.
        if fast == P {
            c.push(LocalGet(P));
        } else {
            c.extend([LocalGet(MAX), I32Const(1), I32Add, LocalTee(fast)]);
        }
        c.extend([
            LocalGet(width),
            I32Mul,
            LocalSet(slow),
            Else,
            LocalGet(slow),
            LocalGet(MAX),
            I32GtS,
            If(E),
            LocalGet(fast),
            LocalGet(width),
            I32Mul,
            LocalTee(STEP),
            LocalGet(N),
            I32Mul,
            LocalSet(slow),
            Else,
            LocalGet(fast),
            LocalGet(width),
            I32Mul,
            LocalTee(slow),
            LocalGet(height),
            I32Mul,
            LocalSet(STEP),
            End,
            End,
        ]);
    }
    c.push(End);
}
