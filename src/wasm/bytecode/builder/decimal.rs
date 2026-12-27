//! Write short fixed-point numbers directly to a builder. No guest allocation
//! or host crossing on success. The general formatter handles growth, special
//! values, exponential notation and values requiring more precision.
use super::*;

pub(super) fn append(
    layout: Layout,
    double: bool,
    [buffer, length, receiver]: [u32; 3],
    code: &mut Vec<W<'static>>,
) -> [ValType; 7] {
    use W::*;
    let (x, scaled, scale, places, magnitude, cursor, point) = (9, 10, 11, 12, 13, 14, 15);
    code.extend([
        Block(BlockType::Empty),
        LocalGet(buffer),
        ArrayLen,
        LocalGet(length),
        I32Sub,
        // Sign, seven integer digits, decimal point and six more digits.
        I32Const(15),
        I32LtS,
        BrIf(0),
        LocalGet(1),
    ]);
    if !double {
        code.push(F64PromoteF32);
    }
    code.extend([
        F64Abs,
        LocalTee(x),
        F64Const(0.001.into()),
        F64Ge,
        LocalGet(x),
        F64Const(10_000_000.0.into()),
        F64Lt,
        I32And,
        I32Eqz,
        BrIf(0),
        // A representable decimal with at most 13 significant digits has
        // a unique candidate on this grid. Test the coarsest grid first.
        // All candidate integers and powers of ten fit exactly in f64.
        F64Const(1.0.into()),
        LocalSet(scale),
        Loop(BlockType::Empty),
        LocalGet(places),
        I32Const(1),
        I32Add,
        LocalSet(places),
        LocalGet(x),
        LocalGet(scale),
        F64Const(10.0.into()),
        F64Mul,
        LocalTee(scale),
        F64Mul,
        F64Nearest,
        LocalTee(scaled),
    ]);
    if !double {
        // Stay well below the single-precision spacing limit. Require the
        // decimal to round-trip even after exact promotion to f64.
        code.extend([
            F64Const(8_000_000.0.into()),
            F64Gt,
            BrIf(1),
            LocalGet(scaled),
        ]);
    }
    code.extend([
        LocalGet(scale),
        F64Div,
        LocalGet(x),
        F64Ne,
        If(BlockType::Empty),
        LocalGet(places),
        I32Const(6),
        I32Eq,
        BrIf(2),
        Br(1),
        End,
        End,
        LocalGet(scaled),
        I64TruncF64U,
        LocalSet(magnitude),
        // Count whole digits (including the leading zero below one).
        LocalGet(length),
        LocalSet(cursor),
        LocalGet(1),
    ]);
    if !double {
        code.push(F64PromoteF32);
    }
    code.extend([
        F64Const(0.0.into()),
        F64Lt,
        If(BlockType::Empty),
        LocalGet(buffer),
        LocalGet(cursor),
        I32Const(45),
        ArraySet(layout.chars),
        LocalGet(cursor),
        I32Const(1),
        I32Add,
        LocalSet(cursor),
        End,
        LocalGet(x),
        I32TruncF64U,
        LocalSet(point),
        Loop(BlockType::Empty),
        LocalGet(cursor),
        I32Const(1),
        I32Add,
        LocalSet(cursor),
        LocalGet(point),
        I32Const(10),
        I32DivU,
        LocalTee(point),
        BrIf(0),
        End,
        LocalGet(cursor),
        I32Const(1),
        I32Add,
        LocalTee(point),
        LocalGet(places),
        I32Add,
        LocalTee(cursor),
        LocalSet(places),
        Loop(BlockType::Empty),
        LocalGet(cursor),
        LocalGet(point),
        I32Eq,
        If(BlockType::Empty),
        LocalGet(buffer),
        LocalGet(cursor),
        I32Const(1),
        I32Sub,
        LocalTee(cursor),
        I32Const(46),
        ArraySet(layout.chars),
        End,
        LocalGet(buffer),
        LocalGet(cursor),
        I32Const(1),
        I32Sub,
        LocalTee(cursor),
        LocalGet(magnitude),
        I64Const(10),
        I64RemU,
        I32WrapI64,
        I32Const(48),
        I32Add,
        ArraySet(layout.chars),
        LocalGet(magnitude),
        I64Const(10),
        I64DivU,
        LocalTee(magnitude),
        I64Const(0),
        I64Ne,
        LocalGet(cursor),
        LocalGet(point),
        I32GeU,
        I32Or,
        BrIf(0),
        End,
        LocalGet(receiver),
        LocalGet(places),
        layout.set(LENGTH),
        LocalGet(0),
        Return,
        End,
    ]);
    [
        ValType::F64,
        ValType::F64,
        ValType::F64,
        ValType::I32,
        ValType::I64,
        ValType::I32,
        ValType::I32,
    ]
}
