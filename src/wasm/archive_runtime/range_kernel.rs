//! The same pure reduction runs in the caller and in private worker instances.
//! All operations wrap, and all supported folds are associative modulo 2^32.
use super::parallel_int::range as op;
use wasm_encoder::{BlockType::Empty, Instruction as W};

/// Emit a fold over [index, end) with unsigned bounds, consuming index.
/// The caller applies the Java seed once after combining all partitions.
pub fn emit(
    program: u64,
    index: u32,
    end: u32,
    total: u32,
    lanes: u32,
    args: &[W<'static>],
) -> Option<Vec<W<'static>>> {
    let fold = op::Fold::decode(program)?;
    let (combine, parallel) = match fold {
        op::Fold::Add => (W::I32Add, W::I32x4Add),
        op::Fold::Mul => (W::I32Mul, W::I32x4Mul),
        op::Fold::And => (W::I32And, W::V128And),
        op::Fold::Or => (W::I32Or, W::V128Or),
        op::Fold::Xor => (W::I32Xor, W::V128Xor),
    };
    let mut expr = program & ((1 << op::TAG_SHIFT) - 1);
    let mut scalar = Vec::new();
    let mut vector = Vec::new();
    let mut varies = Vec::new();
    let mut simd = true;
    while expr != 0 {
        let symbol = expr & 15;
        expr >>= 4;
        match symbol {
            op::INDEX => {
                scalar.push(W::LocalGet(index));
                vector.extend([
                    W::LocalGet(index),
                    W::I32x4Splat,
                    W::V128Const((1i128 << 32) | (2i128 << 64) | (3i128 << 96)),
                    W::I32x4Add,
                ]);
                varies.push(true);
            }
            op::FIRST..=op::LAST => {
                let arg = args.get((symbol - op::FIRST) as usize)?;
                scalar.push(arg.clone());
                vector.extend([arg.clone(), W::I32x4Splat]);
                varies.push(false);
            }
            _ => {
                let rhs = varies.pop()?;
                *varies.last_mut()? |= rhs;
                // Wasm SIMD has one shift count for all four lanes.
                if matches!(symbol, op::SHL | op::SHR | op::USHR) {
                    simd &= !rhs;
                    vector.push(W::I32x4ExtractLane(0));
                }
                let (one, four) = match symbol {
                    op::ADD => (W::I32Add, W::I32x4Add),
                    op::SUB => (W::I32Sub, W::I32x4Sub),
                    op::MUL => (W::I32Mul, W::I32x4Mul),
                    op::AND => (W::I32And, W::V128And),
                    op::OR => (W::I32Or, W::V128Or),
                    op::XOR => (W::I32Xor, W::V128Xor),
                    op::SHL => (W::I32Shl, W::I32x4Shl),
                    op::SHR => (W::I32ShrS, W::I32x4ShrS),
                    op::USHR => (W::I32ShrU, W::I32x4ShrU),
                    _ => return None,
                };
                scalar.push(one);
                vector.push(four);
            }
        }
    }
    if varies.len() != 1 {
        return None;
    }
    let mut code = vec![W::I32Const(fold.identity())];
    if simd {
        code.extend([
            W::I32x4Splat,
            W::LocalSet(lanes),
            W::Block(Empty),
            W::Loop(Empty),
            W::LocalGet(end),
            W::LocalGet(index),
            W::I32Sub,
            W::I32Const(4),
            W::I32LtU,
            W::BrIf(1),
            W::LocalGet(lanes),
        ]);
        code.extend(vector);
        code.extend([
            parallel,
            W::LocalSet(lanes),
            W::LocalGet(index),
            W::I32Const(4),
            W::I32Add,
            W::LocalSet(index),
            W::Br(0),
            W::End,
            W::End,
        ]);
        for lane in 0..4 {
            code.extend([W::LocalGet(lanes), W::I32x4ExtractLane(lane)]);
            if lane != 0 {
                code.push(combine.clone());
            }
        }
    }
    code.extend([
        W::LocalSet(total),
        W::Block(Empty),
        W::Loop(Empty),
        W::LocalGet(index),
        W::LocalGet(end),
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(total),
    ]);
    code.extend(scalar);
    code.extend([
        combine,
        W::LocalSet(total),
        W::LocalGet(index),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(index),
        W::Br(0),
        W::End,
        W::End,
    ]);
    Some(code)
}
