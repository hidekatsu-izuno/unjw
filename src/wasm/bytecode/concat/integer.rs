//! Size a short all-int interpolation once and fill its single UTF-16
//! array backwards. No temporary decimal strings or passive segments.
use super::*;

pub(super) fn compile<R: Read + Seek>(
    class: &ClassFile,
    site: &DynamicCall<'_>,
    n: u32,
    string: u32,
    linker: &mut Linker<R>,
) -> Result<Option<Body>> {
    let recipe = match site.arguments {
        [] => vec![1u16; n as usize],
        [index] => match class.literal(*index)? {
            Literal::String(s)
                if s.len() <= 48
                    && !s.contains(&2)
                    && s.iter().filter(|&&u| u == 1).count() == n as usize =>
            {
                s
            }
            _ => return Ok(None),
        },
        _ => return Ok(None),
    };
    let chars = linker.classes.load("[C")?;
    let (out, pos, x) = (n, n + 1, n + 2);
    let mut code = vec![W::I32Const(recipe.len() as i32 - n as i32)];
    for i in 0..n {
        magnitude(i, &mut code);
        code.push(W::LocalSet(x));
        digits(x, &mut code);
        code.extend([
            W::I32Add,
            W::LocalGet(i),
            W::I32Const(0),
            W::I32LtS,
            W::I32Add,
        ]);
    }
    code.push(W::LocalSet(pos));
    code.extend([
        W::LocalGet(pos),
        W::ArrayNewDefault(chars),
        W::LocalSet(out),
    ]);
    let dest = [
        W::LocalGet(out),
        W::LocalGet(pos),
        W::I32Const(1),
        W::I32Sub,
        W::LocalTee(pos),
    ];
    let mut i = n;
    for unit in recipe.into_iter().rev() {
        if unit != 1 {
            code.extend(dest.clone());
            code.extend([W::I32Const(unit as i32), W::ArraySet(chars)]);
            continue;
        }
        i -= 1;
        magnitude(i, &mut code);
        code.extend([W::LocalSet(x), W::Loop(BlockType::Empty)]);
        code.extend(dest.clone());
        code.extend([
            W::LocalGet(x),
            W::I32Const(10),
            W::I32RemU,
            W::I32Const(48),
            W::I32Add,
            W::ArraySet(chars),
            W::LocalGet(x),
            W::I32Const(10),
            W::I32DivU,
            W::LocalTee(x),
            W::BrIf(0),
            W::End,
            W::LocalGet(i),
            W::I32Const(0),
            W::I32LtS,
            W::If(BlockType::Empty),
        ]);
        code.extend(dest.clone());
        code.extend([W::I32Const(45), W::ArraySet(chars), W::End]);
    }
    code.extend([W::LocalGet(out), W::StructNew(string), W::End]);
    let array = ValType::Ref(wasm_encoder::RefType {
        nullable: true,
        heap_type: HeapType::Concrete(chars),
    });
    Ok(Some(Body::new([array, ValType::I32, ValType::I32], code)))
}

// Count decimal digits without a second division loop. Use unsigned
// comparisons so wrapping negation also handles Integer.MIN_VALUE.
pub(in crate::wasm::bytecode) fn digits(magnitude: u32, code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalGet(magnitude),
        W::I32Const(100_000),
        W::I32LtU,
        W::If(BlockType::Result(ValType::I32)),
    ]);
    for (base, first) in [(1, 10), (6, 1_000_000)] {
        if base == 6 {
            code.push(W::Else);
        }
        code.push(W::I32Const(base));
        for factor in [1, 10, 100, 1_000] {
            code.extend([
                W::LocalGet(magnitude),
                W::I32Const(first * factor),
                W::I32GeU,
                W::I32Add,
            ]);
        }
    }
    code.push(W::End);
}

pub(in crate::wasm::bytecode) fn magnitude(i: u32, code: &mut Vec<W<'static>>) {
    code.extend([
        W::I32Const(0),
        W::LocalGet(i),
        W::I32Sub,
        W::LocalGet(i),
        W::LocalGet(i),
        W::I32Const(0),
        W::I32LtS,
        W::Select,
    ]);
}
