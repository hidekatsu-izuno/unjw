//! Private Wasm instances for pure integer reductions. Guest values select
//! arithmetic operations, never arbitrary Wasm bytes, imports or branches.
#[cfg(feature = "compiler")]
use super::{Work, dispatch};
#[cfg(feature = "compiler")]
use std::{cell::RefCell, collections::VecDeque, sync::Mutex};
use unjw::wasm::archive_runtime::parallel_int::{self as abi, range as op};
use wasm_encoder::{
    BlockType, CodeSection, ExportKind, ExportSection, Function, FunctionSection, Instruction as W,
    Module, TypeSection, ValType::I32,
};

fn module(mut program: u64) -> Option<Vec<u8>> {
    let fold = op::Fold::decode(program)?;
    program &= (1 << op::TAG_SHIFT) - 1;
    let mut types = TypeSection::new();
    types.ty().function([I32; 6], [I32]);
    let mut funcs = FunctionSection::new();
    funcs.function(0);
    let mut exports = ExportSection::new();
    exports.export("sum", ExportKind::Func, 0);
    let mut f = Function::new([(1, I32)]);
    f.instruction(&W::I32Const(fold.identity()));
    f.instruction(&W::LocalSet(6));
    f.instruction(&W::Loop(BlockType::Empty));
    f.instruction(&W::LocalGet(6));
    let mut depth = 0usize;
    while program != 0 {
        let symbol = program & 15;
        program >>= 4;
        let instruction = match symbol {
            op::INDEX => {
                depth += 1;
                W::LocalGet(0)
            }
            op::FIRST..=op::LAST => {
                depth += 1;
                W::LocalGet(2 + (symbol - op::FIRST) as u32)
            }
            _ => {
                if depth < 2 {
                    return None;
                }
                depth -= 1;
                match symbol {
                    op::ADD => W::I32Add,
                    op::SUB => W::I32Sub,
                    op::MUL => W::I32Mul,
                    op::AND => W::I32And,
                    op::OR => W::I32Or,
                    op::XOR => W::I32Xor,
                    op::SHL => W::I32Shl,
                    op::SHR => W::I32ShrS,
                    op::USHR => W::I32ShrU,
                    _ => return None,
                }
            }
        };
        f.instruction(&instruction);
    }
    if depth != 1 {
        return None;
    }
    for instruction in [
        match fold {
            op::Fold::Add => W::I32Add,
            op::Fold::Mul => W::I32Mul,
            op::Fold::And => W::I32And,
            op::Fold::Or => W::I32Or,
            op::Fold::Xor => W::I32Xor,
        },
        W::LocalSet(6),
        W::LocalGet(0),
        W::I32Const(1),
        W::I32Add,
        W::LocalTee(0),
        W::LocalGet(1),
        W::I32LtU,
        W::BrIf(0),
        W::End,
        W::LocalGet(6),
        W::End,
    ] {
        f.instruction(&instruction);
    }
    let mut code = CodeSection::new();
    code.function(&f);
    let mut module = Module::new();
    module
        .section(&types)
        .section(&funcs)
        .section(&exports)
        .section(&code);
    Some(module.finish())
}

#[cfg(feature = "compiler")]
#[derive(Clone)]
pub(in crate::runtime_cli) struct Kernel {
    program: u64,
    module: wasmtime::Module,
}

#[cfg(feature = "compiler")]
impl Kernel {
    pub(in crate::runtime_cli) fn get(program: u64) -> Option<Self> {
        static CACHE: Mutex<VecDeque<Kernel>> = Mutex::new(VecDeque::new());
        static ENGINE: std::sync::OnceLock<wasmtime::Engine> = std::sync::OnceLock::new();
        let mut cache = CACHE.try_lock().ok()?;
        if let Some(index) = cache.iter().position(|entry| entry.program == program) {
            let entry = cache.remove(index)?;
            cache.push_front(entry.clone());
            return Some(entry);
        }
        let bytes = module(program)?;
        let engine = ENGINE.get_or_init(wasmtime::Engine::default);
        let entry = Self {
            program,
            module: wasmtime::Module::new(engine, bytes).ok()?,
        };
        cache.truncate(15);
        cache.push_front(entry.clone());
        Some(entry)
    }

    pub(in crate::runtime_cli) fn sum(
        &self,
        start: u32,
        end: u32,
        [a, b, c, d]: [i32; 4],
    ) -> Option<i32> {
        if end <= start {
            return Some(op::Fold::decode(self.program)?.identity());
        }
        type Sum = wasmtime::TypedFunc<(u32, u32, i32, i32, i32, i32), i32>;
        thread_local! {
            static INSTANCE: RefCell<Option<(u64,wasmtime::Store<()>,Sum)>> = const { RefCell::new(None) };
        }
        INSTANCE.with(|slot| {
            let mut slot = slot.try_borrow_mut().ok()?;
            if slot
                .as_ref()
                .is_none_or(|(program, _, _)| *program != self.program)
            {
                let mut store = wasmtime::Store::new(self.module.engine(), ());
                let instance = wasmtime::Instance::new(&mut store, &self.module, &[]).ok()?;
                let sum = instance.get_typed_func(&mut store, "sum").ok()?;
                *slot = Some((self.program, store, sum));
            }
            let (_, store, sum) = slot.as_mut()?;
            sum.call(store, (start, end, a, b, c, d)).ok()
        })
    }
}

#[cfg(feature = "compiler")]
pub(in crate::runtime_cli) fn run(
    program: u64,
    count: u32,
    a: i32,
    b: i32,
    c: i32,
    d: i32,
) -> (i32, i32) {
    let len = count as usize;
    if !(2 * abi::GRAIN..=1 << 28).contains(&len) {
        return (0, 0);
    }
    let mut ticket = 0;
    let result = dispatch(
        Work::IntRange(program, len),
        len / abi::GRAIN,
        Some(&mut ticket),
        |pool, n| {
            let fold = op::Fold::decode(program)?;
            let kernel = Kernel::get(program)?;
            let step = count.div_ceil(n as u32);
            let mut sums = vec![None; n];
            let part = |i: u32| kernel.sum(i * step, ((i + 1) * step).min(count), [a, b, c, d]);
            pool.in_place_scope(|scope| {
                let (first, others) = sums.split_first_mut().unwrap();
                for (i, out) in others.iter_mut().enumerate() {
                    scope.spawn(move |_| *out = part(i as u32 + 1));
                }
                *first = part(0);
            });
            sums.into_iter()
                .try_fold(fold.identity(), |s, x| Some(fold.combine(s, x?)))
        },
    );
    match result {
        Some(Some(value)) => (ticket.max(1), value),
        Some(None) => (0, 0),
        None => (ticket.min(0), 0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reject_invalid_expression() {
        for program in [0, op::ADD, 0x11, 0x101, 0xf11, 5 << op::TAG_SHIFT | op::INDEX] {
            assert!(module(program).is_none());
        }
    }

    #[cfg(feature = "compiler")]
    #[test]
    fn fold_parts_include_empty_intervals() {
        use op::Fold::*;
        for fold in [Add, Mul, And, Or, Xor] {
            let program = ((fold as u64) << op::TAG_SHIFT) | op::INDEX | op::FIRST << 4 | op::OR << 8;
            let kernel = Kernel::get(program).unwrap();
            let parts = [(0, 7), (7, 7), (7, 31)];
            let actual = parts.into_iter().fold(123, |acc, (start, end)| {
                fold.combine(acc, kernel.sum(start, end, [1, 0, 0, 0]).unwrap())
            });
            let expected = (0..31).fold(123, |acc, i| fold.combine(acc, i | 1));
            assert_eq!(actual, expected);
        }
    }

    #[cfg(feature = "compiler")]
    #[test]
    fn range_kernel_reuses_code_with_new_arguments() {
        let program = op::INDEX | op::FIRST << 4 | op::MUL << 8 | op::INDEX << 12 | op::XOR << 16;
        let kernel = Kernel::get(program).unwrap();
        for factor in [13, i32::MAX, -71] {
            let expected = (13i32..10007)
                .map(|i| i.wrapping_mul(factor) ^ i)
                .fold(0, i32::wrapping_add);
            assert_eq!(kernel.sum(13, 10007, [factor, 0, 0, 0]), Some(expected));
        }
    }
}

/// Detached kernels are shared by Java continuations and HTTP exchanges.
/// The generated kernel has no imports or guest references.
#[cfg(feature = "compiler")]
pub(in crate::runtime_cli) fn submit(
    program: u64, count: u32, args: [i32; 4],
) -> wasmtime::Result<Option<std::sync::mpsc::Receiver<Option<i32>>>> {
    if !(2 * abi::GRAIN..=1 << 28).contains(&(count as usize)) {
        return Ok(None);
    }
    super::submit(|| Ok(Kernel::get(program)), move |kernel| kernel.sum(0, count, args))
}
