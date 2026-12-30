//! Binary16 Number values from the incubating vector API.
use super::*;
use crate::wasm::archive_runtime::{big_decimal as decimal, half};

pub(in crate::wasm::bytecode) const CONSTANTS: &[&str] = &[
    "POSITIVE_INFINITY", "NEGATIVE_INFINITY", "NaN", "MAX_VALUE", "MIN_NORMAL", "MIN_VALUE",
];

pub(in crate::wasm::bytecode) fn constant(name: &str) -> i32 {
    match name {
        "POSITIVE_INFINITY" => 0x7c00,
        "NEGATIVE_INFINITY" => 0xfc00,
        "NaN" => 0x7e00,
        "MAX_VALUE" => 0x7bff,
        "MIN_NORMAL" => 0x0400,
        "MIN_VALUE" => 1,
        _ => unreachable!(),
    }
}

const UNARY: &str = "(Ljdk/incubator/vector/Float16;)Ljdk/incubator/vector/Float16;";
const BINARY: &str = "(Ljdk/incubator/vector/Float16;Ljdk/incubator/vector/Float16;)Ljdk/incubator/vector/Float16;";

#[derive(Clone, Copy)]
pub(super) enum Op {
    FromInt,
    FromLong,
    FromFloat,
    FromDecimal,
    FromBits,
    ToFloat,
    ToDouble,
    ToInt,
    ToLong,
    ToBits,
    Multiply,
    Unary(i32),
    Hex,
}

impl Op {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (Float16, "valueOf", "(I)Ljdk/incubator/vector/Float16;") => Self::FromInt,
        (Float16, "valueOf", "(J)Ljdk/incubator/vector/Float16;") => Self::FromLong,
        (Float16, "valueOf", "(F)Ljdk/incubator/vector/Float16;") => Self::FromFloat,
        (Float16, "valueOf", "(Ljava/math/BigDecimal;)Ljdk/incubator/vector/Float16;") => Self::FromDecimal,
        (Float16, "shortBitsToFloat16", "(S)Ljdk/incubator/vector/Float16;") => Self::FromBits,
        (Float16, "float16ToRawShortBits", "(Ljdk/incubator/vector/Float16;)S") => Self::ToBits,
        (Float16, "floatValue", "()F") => Self::ToFloat,
        (Float16, "doubleValue", "()D") => Self::ToDouble,
        (Float16, "intValue", "()I") => Self::ToInt,
        (Float16, "longValue", "()J") => Self::ToLong,
        (Float16, "multiply", BINARY) => Self::Multiply,
        (Float16, "nextUp", UNARY) => Self::Unary(half::NEXT_UP),
        (Float16, "nextDown", UNARY) => Self::Unary(half::NEXT_DOWN),
        (Float16, "ulp", UNARY) => Self::Unary(half::ULP),
        (Float16, "toHexString", "(Ljdk/incubator/vector/Float16;)Ljava/lang/String;") => Self::Hex,
    }

    pub(super) fn flags(self) -> u16 {
        match self {
            Self::ToFloat | Self::ToDouble | Self::ToLong | Self::ToInt => PUBLIC,
            _ => PUBLIC | STATIC,
        }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        let mut locals = Vec::new();
        let convert = linker.import(Import::ConvertHalf);
        let load_float = |local, out: &mut Vec<W<'static>>| {
            field(class, 0, local, out);
            out.extend([W::I32Const(half::TO_FLOAT), W::Call(convert), W::F32ReinterpretI32]);
        };
        match self {
            Self::ToFloat | Self::ToDouble | Self::ToInt | Self::ToLong => {
                load_float(0, code);
                match self {
                    Self::ToDouble => code.push(W::F64PromoteF32),
                    Self::ToInt => code.push(W::I32TruncSatF32S),
                    Self::ToLong => code.push(W::I64TruncSatF32S),
                    _ => {}
                }
                return Ok(locals);
            }
            Self::ToBits => {
                nonnull(0, linker, code);
                field(class, 0, 0, code);
                code.push(W::I32Extend16S);
                return Ok(locals);
            }
            Self::Hex => {
                nonnull(0, linker, code);
                let chars = linker.classes.load("[C")?;
                code.push(W::ArrayNewFixed { array_type_index: chars, array_size: 0 });
                field(class, 0, 0, code);
                code.extend([
                    W::I64ExtendI32U,
                    W::I32Const(2),
                    W::Call(linker.import(Import::FormatHexFloating)),
                    W::RefCastNonNull(HeapType::Concrete(chars)),
                    W::StructNew(linker.runtime_string()),
                ]);
                return Ok(locals);
            }
            Self::FromBits => code.extend([W::LocalGet(0), W::I32Const(0xffff), W::I32And]),
            Self::FromDecimal => {
                nonnull(0, linker, code);
                let owner = linker.classes.load_builtin(Builtin::Crypto(BigDecimal));
                locals = big_decimal::read(decimal::HALF_BITS, 16, owner, linker, code)?;
            }
            Self::Unary(operation) => {
                nonnull(0, linker, code);
                field(class, 0, 0, code);
                code.extend([W::I32Const(operation), W::Call(convert)]);
            }
            Self::FromInt | Self::FromLong | Self::FromFloat | Self::Multiply => {
                match self {
                    Self::FromInt => code.extend([W::LocalGet(0), W::F32ConvertI32S]),
                    Self::FromLong => code.extend([W::LocalGet(0), W::F32ConvertI64S]),
                    Self::FromFloat => code.push(W::LocalGet(0)),
                    Self::Multiply => {
                        // Two eleven-bit significands multiply exactly in binary32.
                        nonnull(0, linker, code);
                        nonnull(1, linker, code);
                        load_float(0, code);
                        load_float(1, code);
                        code.push(W::F32Mul);
                    }
                    _ => unreachable!(),
                }
                code.extend([
                    W::I32ReinterpretF32,
                    W::I32Const(half::FROM_FLOAT),
                    W::Call(convert),
                    W::I32Const(0xffff),
                    W::I32And,
                ]);
            }
        }
        code.push(W::StructNew(class));
        Ok(locals)
    }
}
