//! Fixed-length, method-private integer and boolean arrays. The abstract operand stack
//! carries array identities, so no pointer can be returned or stored in Java.
//! Failed bounds checks replay the pure prefix using ordinary Java arrays.
use super::*;
use wasm_encoder::{MemArg, MemArgTarget};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Array {
    offset: u32,
    boolean: bool,
    pub(super) length: i32,
}

pub(super) fn size(ops: &[(usize, Op)]) -> Option<u32> {
    let mut total = 0u32;
    for (i, (_, op)) in ops.iter().enumerate() {
        if let Op::NewArray(desc) = op {
            if desc != "[I" && desc != "[Z" {
                return None;
            }
            let Op::Constant(Number::Int(n @ 0..)) = ops.get(i.checked_sub(1)?)?.1 else {
                return None;
            };
            total =
                total.checked_add((n as u32).checked_mul(if desc == "[I" { 4 } else { 1 })?)?;
        }
    }
    (4096..=super::super::MAX_STAGE_PAGES as u32 * 65536)
        .contains(&total)
        .then_some(total)
}

pub(super) fn reserve<R: Read + Seek>(s: &mut State, bytes: u32, link: &mut Linker<R>) {
    let pages = bytes.div_ceil(65536) as i32;
    s.code.extend([
        W::Call(link.scratch_available()),
        W::I32Eqz,
        W::BrIf(0),
        W::MemorySize(0),
        W::I32Const(pages),
        W::I32LtU,
        W::If(BlockType::Empty),
        W::I32Const(pages),
        W::MemorySize(0),
        W::I32Sub,
        W::MemoryGrow(0),
        W::I32Const(-1),
        W::I32Eq,
        W::BrIf(1),
        W::End,
    ]);
}

pub(super) fn allocate(
    s: &mut State,
    offset: &mut u32,
    desc: &str,
    length: i32,
    slot: u16,
) -> Option<()> {
    let bytes = length * if desc == "[I" { 4 } else { 1 };
    let info = Array {
        boolean: desc == "[Z",
        offset: *offset,
        length,
    };
    if s.refs.insert(slot, Buffer(info)).is_some() {
        return None;
    }
    s.code.extend([
        W::I32Const(*offset as i32),
        W::I32Const(0),
        W::I32Const(bytes),
        W::MemoryFill(0),
    ]);
    *offset += bytes as u32;
    Some(())
}

pub(super) fn access(s: &mut State, kind: u8, write: bool) -> Option<()> {
    let value = s.locals.fresh_i32();
    let index = s.locals.fresh_i32();
    if write {
        s.take(&[Int])?;
        s.code.push(W::LocalSet(value));
    }
    s.take(&[Int])?;
    let Buffer(a) = s.stack.pop()? else {
        return None;
    };
    if a.boolean != (kind == b'B') {
        return None;
    }
    let mem = MemArg {
        align: if a.boolean { 0 } else { 2 },
        offset: a.offset as u64,
        target: MemArgTarget::Memory(0),
        ordering: None,
    };
    s.code.extend([
        W::LocalTee(index),
        W::I32Const(a.length),
        W::I32GeU,
        W::BrIf(s.fallback),
        W::LocalGet(index),
    ]);
    if a.boolean {
        if write {
            s.code.extend([
                W::LocalGet(value),
                W::I32Const(1),
                W::I32And,
                W::I32Store8(mem),
            ]);
        } else {
            s.code.push(W::I32Load8U(mem));
            s.stack.push(Int);
        }
        return Some(());
    }
    s.code.extend([W::I32Const(2), W::I32Shl]);
    if write {
        s.code.extend([W::LocalGet(value), W::I32Store(mem)]);
    } else {
        s.code.push(W::I32Load(mem));
        s.stack.push(Int);
    }
    Some(())
}

// Only normalized boolean bytes reach this kernel. One word gives both
// the number of selected lanes and, by convolution, their index sum.
pub(super) fn preheader(s: &mut State, plan: byte_loop::Plan, entries: &mut Vec<usize>) {
    use byte_loop::Action;
    let byte_loop::Plan {
        slot,
        counter,
        limit,
        inclusive,
        action,
    } = plan;
    let Some(Buffer(a)) = s.refs.get(&slot) else {
        return;
    };
    if !a.boolean {
        return;
    }
    let mem = MemArg {
        align: 0,
        offset: a.offset as u64,
        target: MemArgTarget::Memory(0),
        ordering: None,
    };
    let end = s.locals.fresh_i32();
    let step = s.locals.fresh_i32();
    let code = &mut s.code;
    code.extend([
        W::Block(BlockType::Empty),
        W::LocalGet(counter),
        W::I32Const(0),
        W::I32LtS,
        W::BrIf(0),
        limit,
        W::I32Const(inclusive as i32),
        W::I32Add,
        W::LocalTee(end),
        W::I32Const(a.length),
        W::I32GtU,
        W::BrIf(0),
    ]);
    let value = s.locals.fresh_i32();
    if let Action::Fill(v, stride) = &action {
        // Eight increments and the bound must fit even on the last group.
        code.extend([
            stride.clone(),
            W::LocalTee(step),
            W::I32Const(1),
            W::I32Sub,
            W::I32Const((i32::MAX - a.length) / 8),
            W::I32GeU,
            W::BrIf(0),
            v.clone(),
            W::I32Const(1),
            W::I32And,
            W::LocalSet(value),
        ]);
    } else {
        code.extend([W::I32Const(1), W::LocalSet(step)]);
    }
    code.extend([
        W::LocalGet(end),
        W::LocalGet(step),
        W::I32Const(7),
        W::I32Mul,
        W::I32Sub,
        W::LocalSet(end),
        W::Loop(BlockType::Empty),
    ]);
    entries.push(code.len());
    code.extend([
        W::LocalGet(counter),
        W::LocalGet(end),
        W::I32GeS,
        W::BrIf(1),
    ]);
    match action {
        Action::Fill(..) => {
            for _ in 0..8 {
                code.extend([
                    W::LocalGet(counter),
                    W::LocalGet(value),
                    W::I32Store8(mem),
                    W::LocalGet(counter),
                    W::LocalGet(step),
                    W::I32Add,
                    W::LocalSet(counter),
                ]);
            }
        }
        Action::Filter { zero, sums } => {
            let bits = wide(s.locals);
            let count = wide(s.locals);
            code.extend([W::LocalGet(counter), W::I64Load(mem)]);
            if zero {
                code.extend([W::I64Const(0x0101010101010101), W::I64Xor]);
            }
            code.extend([W::LocalTee(bits), W::I64Popcnt, W::LocalSet(count)]);
            for (acc, index) in sums {
                code.extend([W::LocalGet(acc), W::LocalGet(count)]);
                if index {
                    // The high byte is sum(lane * flag[lane]); no byte exceeds 28.
                    code.extend([
                        W::LocalGet(counter),
                        W::I64ExtendI32U,
                        W::I64Mul,
                        W::LocalGet(bits),
                        W::I64Const(0x0001020304050607),
                        W::I64Mul,
                        W::I64Const(56),
                        W::I64ShrU,
                        W::I64Add,
                    ]);
                }
                code.extend([W::I64Add, W::LocalSet(acc)]);
            }
            code.extend([
                W::LocalGet(counter),
                W::I32Const(8),
                W::I32Add,
                W::LocalSet(counter),
            ]);
        }
    }
    code.extend([W::Br(0), W::End, W::End]);
}

// Small innermost loops over private memory have no callbacks or scheduler
// transfers. Duplicate only the block contents, leaving the surrounding
// loop and all relative branch depths unchanged. Every copy retains the
// original exit test, so a short tail, break, or side exit needs no replay.
pub(super) fn unroll(code: &mut Instructions, entries: &mut [usize]) {
    let mut budget = 768;
    for site in (0..entries.len()).rev() {
        let entry = entries[site];
        let mut begin = entry;
        while begin > 0 && matches!(code[begin - 1], W::Block(BlockType::Empty)) {
            begin -= 1;
        }
        if begin == entry || begin == 0 || !matches!(code[begin - 1], W::Loop(BlockType::Empty)) {
            continue;
        }
        let mut depth = entry - begin;
        let mut memory = false;
        let mut exit = false;
        let mut back = None;
        for (pc, op) in code.iter().enumerate().skip(entry).take(96) {
            match op {
                W::Loop(_) | W::Call(_) | W::Return | W::MemoryFill(_) => break,
                W::Block(_) | W::If(_) => depth += 1,
                W::End if depth == 0 => break,
                W::End => depth -= 1,
                W::I32Load(_) | W::I32Store(_) => memory = true,
                W::BrIf(d) if *d as usize > depth => exit = true,
                W::Br(0) if depth == 0 => {
                    back = Some(pc);
                    break;
                }
                _ => {}
            }
        }
        let Some(back) = back else { continue };
        if !memory
            || !exit
            || !matches!(code.get(back + 1), Some(W::End))
            || 3 * (back - begin) > budget
        {
            continue;
        }
        let extra: Instructions = code[begin..back]
            .iter()
            .cycle()
            .take(3 * (back - begin))
            .cloned()
            .collect();
        budget -= extra.len();
        for later in &mut entries[site + 1..] {
            *later += extra.len();
        }
        code.splice(back..back, extra);
        trace_optimization("private-unroll");
    }
}
