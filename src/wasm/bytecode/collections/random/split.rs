//! SplitMix state and Java's SplittableRandom mixing functions.
use super::*;

pub(super) const OWNER_SPLIT: Builtin = Builtin::Collections(Class::SplittableRandom);
const GAMMA: u32 = 1;
const GOLDEN: i64 = -7046029254386353131;

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Operation {
    Seeded,
    Default,
    Split,
    Int,
    Long,
    Double,
    Boolean,
}

fn step(class: u32, tmp: u32, code: &mut Vec<W<'static>>) {
    code.extend([W::LocalGet(0), cast(class)]);
    field(class, SEED, 0, code);
    field(class, GAMMA, 0, code);
    code.extend([
        W::I64Add,
        W::LocalTee(tmp),
        W::StructSet {
            struct_type_index: class,
            field_index: SEED,
        },
    ]);
}

fn xor_shift(tmp: u32, n: i64, code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalGet(tmp),
        W::LocalGet(tmp),
        W::I64Const(n),
        W::I64ShrU,
        W::I64Xor,
    ]);
}

fn mix(tmp: u32, stages: [(i64, i64); 2], code: &mut Vec<W<'static>>) {
    for (shift, multiplier) in stages {
        xor_shift(tmp, shift, code);
        code.extend([W::I64Const(multiplier), W::I64Mul, W::LocalSet(tmp)]);
    }
}
pub(super) fn mix64(tmp: u32, code: &mut Vec<W<'static>>) {
    mix(
        tmp,
        [(30, -4658895280553007687), (27, -7723592293110705685)],
        code,
    );
    xor_shift(tmp, 31, code);
}
pub(super) fn murmur64(tmp: u32, code: &mut Vec<W<'static>>) {
    mix(
        tmp,
        [(33, -49064778989728563), (33, -4265267296055464877)],
        code,
    );
    xor_shift(tmp, 33, code);
}
pub(super) fn gamma(tmp: u32, code: &mut Vec<W<'static>>) {
    murmur64(tmp, code);
    code.extend([W::I64Const(1), W::I64Or, W::LocalSet(tmp)]);
    xor_shift(tmp, 1, code);
    code.extend([
        W::I64Popcnt,
        W::I64Const(24),
        W::I64LtU,
        W::If(BlockType::Result(ValType::I64)),
        W::LocalGet(tmp),
        W::I64Const(-6148914691236517206),
        W::I64Xor,
        W::Else,
        W::LocalGet(tmp),
        W::End,
    ]);
}

impl Operation {
    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        const TMP: u32 = 1;
        match self {
            Self::Seeded => {
                store(class, SEED, [W::LocalGet(1)], code);
                store(class, GAMMA, [W::I64Const(GOLDEN)], code);
                return Ok(vec![]);
            }
            Self::Default => {
                default_seed(class, 2, linker, code)?;
                code.extend([W::LocalTee(TMP), W::LocalGet(0), cast(class)]);
                mix64(TMP, code);
                code.extend([
                    W::StructSet {
                        struct_type_index: class,
                        field_index: SEED,
                    },
                    W::I64Const(GOLDEN),
                    W::I64Add,
                    W::LocalSet(TMP),
                    W::LocalGet(0),
                    cast(class),
                ]);
                gamma(TMP, code);
                code.push(W::StructSet {
                    struct_type_index: class,
                    field_index: GAMMA,
                });
            }
            Self::Split => {
                step(class, TMP, code);
                mix64(TMP, code);
                step(class, TMP, code);
                gamma(TMP, code);
                code.push(W::StructNew(class));
            }
            Self::Int | Self::Boolean => {
                step(class, TMP, code);
                mix(
                    TMP,
                    [(33, 7109453100751455733), (28, -3808689974395783757)],
                    code,
                );
                code.extend([W::LocalGet(TMP), W::I64Const(32), W::I64ShrU, W::I32WrapI64]);
                if matches!(self, Self::Boolean) {
                    code.extend([W::I32Const(0), W::I32LtS]);
                }
            }
            Self::Long | Self::Double => {
                step(class, TMP, code);
                mix64(TMP, code);
                if matches!(self, Self::Double) {
                    code.extend([
                        W::I64Const(11),
                        W::I64ShrU,
                        W::F64ConvertI64U,
                        W::F64Const((1.0 / 9007199254740992.0_f64).into()),
                        W::F64Mul,
                    ]);
                }
            }
        }
        Ok(vec![ValType::I64])
    }
}

// One sequence per generator class, including calls from dynamically
// defined classes in the same guest. Zero is a legitimate seed.
pub(super) fn default_seed<R: Read + Seek>(
    class: u32,
    stride: i64,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let owner = linker.classes.name(class);
    let counter_name = format!("{owner}/defaultSeed");
    let initialized_name = format!("{owner}/defaultSeedInitialized");
    let counter = linker.builtin_global(&counter_name, Value::Long);
    let initialized = linker.builtin_global(&initialized_name, Value::Int);
    let now = static_call(class, Builtin::System, "nanoTime", "()J", linker)?;
    code.extend([
        W::GlobalGet(initialized),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::Call(now),
        W::Call(linker.import(Import::RandomInitialSeed)),
        W::GlobalSet(counter),
        W::I32Const(1),
        W::GlobalSet(initialized),
        W::End,
        W::GlobalGet(counter),
        W::GlobalGet(counter),
        W::I64Const(GOLDEN.wrapping_mul(stride)),
        W::I64Add,
        W::GlobalSet(counter),
    ]);
    Ok(())
}
