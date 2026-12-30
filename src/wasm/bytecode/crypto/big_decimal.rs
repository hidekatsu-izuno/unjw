//! BigDecimal operations over an immutable unscaled value and a signed scale.

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{AbstractHeapType, BlockType, HeapType, Instruction as W, ValType};

use crate::{
    java::classfile::{BRIDGE, PUBLIC, STATIC, SYNTHETIC},
    wasm::archive_runtime::{Import, big_decimal as op, big_integer as int},
};

use super::{
    Builtin, Class, Class::*, EXTERN, Linker, PAYLOAD, cast, fail_if, field, instance, native,
    nonnull, set_field, standard,
};
use crate::wasm::bytecode::{concat, documents::virtual_call, exceptions, link::NULL_REF};

const DECIMAL: &str = "()Ljava/math/BigDecimal;";
const CONTEXT: &str = "(Ljava/math/MathContext;)Ljava/math/BigDecimal;";
const OPERAND: &str = "(Ljava/math/BigDecimal;)Ljava/math/BigDecimal;";
const BINARY_CONTEXT: &str = "(Ljava/math/BigDecimal;Ljava/math/MathContext;)Ljava/math/BigDecimal;";
const PAIR_CONTEXT: &str = "(Ljava/math/BigDecimal;Ljava/math/MathContext;)[Ljava/math/BigDecimal;";
const ARRAY: &str = "[Ljava/math/BigDecimal;";
const PAIR: &str = "(Ljava/math/BigDecimal;)[Ljava/math/BigDecimal;";
const SCALE: &str = "(I)Ljava/math/BigDecimal;";
const INTEGER: &str = "()Ljava/math/BigInteger;";
const STRING: &str = "()Ljava/lang/String;";
const NUMBER_FORMAT: Builtin = Builtin::NumberFormatException;
const ARITHMETIC: Builtin = Builtin::ArithmeticException;
const ROUNDING: Builtin = Builtin::Crypto(RoundingMode);

#[derive(Clone, Copy)]
pub(super) enum Source {
    Int,
    Long,
    BigInt { scaled: bool },
    ExactDouble,
    String,
    Chars { range: bool },
}

#[derive(Clone, Copy)]
pub(super) enum Op {
    Init(Source),
    InitContext(Source),
    Context(i32),
    SignedContext(bool),
    Ulp,
    ContextPair(bool),
    Value { scaled: bool },
    ValueDouble,
    Scale,
    Sign,
    Hash,
    Equals,
    Compare { bridge: bool },
    Limit { max: bool },
    Format(i32),
    Read { operation: i32, bits: i32 },
    Integral { exact: bool },
    Unscaled,
    Plus,
    RoundContext(bool),
    Binary(i32),
    DividePair(bool),
    Unary { operation: i32, argument: bool },
    RoundedScale { legacy: bool },
    Divide { scaled: bool, legacy: bool },
    RoundingValues,
    RoundingValueOf { legacy: bool },
}

impl Op {
    runtime_methods! {
        class, name, descriptor => Self;
        (BigDecimal, "<init>", "(I)V") => Self::Init(Source::Int),
        (BigDecimal, "<init>", "(J)V") => Self::Init(Source::Long),
        (BigDecimal, "<init>", "(D)V") => Self::Init(Source::ExactDouble),
        (BigDecimal, "<init>", "(Ljava/math/BigInteger;)V") => Self::Init(Source::BigInt { scaled: false }),
        (BigDecimal, "<init>", "(Ljava/math/BigInteger;I)V") => Self::Init(Source::BigInt { scaled: true }),
        (BigDecimal, "<init>", "(Ljava/lang/String;)V") => Self::Init(Source::String),
        (BigDecimal, "<init>", "([C)V") => Self::Init(Source::Chars { range: false }),
        (BigDecimal, "<init>", "([CII)V") => Self::Init(Source::Chars { range: true }),
        (BigDecimal, "<init>", "(ILjava/math/MathContext;)V") => Self::InitContext(Source::Int),
        (BigDecimal, "<init>", "(JLjava/math/MathContext;)V") => Self::InitContext(Source::Long),
        (BigDecimal, "<init>", "(DLjava/math/MathContext;)V") => Self::InitContext(Source::ExactDouble),
        (BigDecimal, "<init>", "(Ljava/math/BigInteger;Ljava/math/MathContext;)V") => Self::InitContext(Source::BigInt { scaled: false }),
        (BigDecimal, "<init>", "(Ljava/math/BigInteger;ILjava/math/MathContext;)V") => Self::InitContext(Source::BigInt { scaled: true }),
        (BigDecimal, "<init>", "(Ljava/lang/String;Ljava/math/MathContext;)V") => Self::InitContext(Source::String),
        (BigDecimal, "<init>", "([CLjava/math/MathContext;)V") => Self::InitContext(Source::Chars { range: false }),
        (BigDecimal, "<init>", "([CIILjava/math/MathContext;)V") => Self::InitContext(Source::Chars { range: true }),
        (BigDecimal, "abs" | "negate", CONTEXT) => Self::SignedContext(name == "abs"),
        (BigDecimal, "ulp", DECIMAL) => Self::Ulp,
        (BigDecimal, "add", BINARY_CONTEXT) => Self::Context(op::ADD),
        (BigDecimal, "subtract", BINARY_CONTEXT) => Self::Context(op::SUBTRACT),
        (BigDecimal, "multiply", BINARY_CONTEXT) => Self::Context(op::MULTIPLY),
        (BigDecimal, "divide", BINARY_CONTEXT) => Self::Context(op::DIVIDE_EXACT),
        (BigDecimal, "divideToIntegralValue", BINARY_CONTEXT) => Self::Context(op::DIVIDE_INTEGRAL),
        (BigDecimal, "remainder", BINARY_CONTEXT) => Self::ContextPair(false),
        (BigDecimal, "divideAndRemainder", PAIR_CONTEXT) => Self::ContextPair(true),
        (BigDecimal, "pow", "(ILjava/math/MathContext;)Ljava/math/BigDecimal;") => Self::Context(op::POWER),
        (BigDecimal, "sqrt", CONTEXT) => Self::Context(op::SQRT),
        (BigDecimal, "valueOf", "(J)Ljava/math/BigDecimal;") => Self::Value { scaled: false },
        (BigDecimal, "valueOf", "(JI)Ljava/math/BigDecimal;") => Self::Value { scaled: true },
        (BigDecimal, "valueOf", "(D)Ljava/math/BigDecimal;") => Self::ValueDouble,
        (BigDecimal, "scale", "()I") => Self::Scale,
        (BigDecimal, "signum", "()I") => Self::Sign,
        (BigDecimal, "hashCode", "()I") => Self::Hash,
        (BigDecimal, "equals", "(Ljava/lang/Object;)Z") => Self::Equals,
        (BigDecimal, "compareTo", "(Ljava/math/BigDecimal;)I") => Self::Compare { bridge: false },
        (BigDecimal, "compareTo", "(Ljava/lang/Object;)I") => Self::Compare { bridge: true },
        (BigDecimal, "min", OPERAND) => Self::Limit { max: false },
        (BigDecimal, "max", OPERAND) => Self::Limit { max: true },
        (BigDecimal, "toString", STRING) => Self::Format(op::SCIENTIFIC),
        (BigDecimal, "toPlainString", STRING) => Self::Format(op::PLAIN),
        (BigDecimal, "toEngineeringString", STRING) => Self::Format(op::ENGINEERING),
        (BigDecimal, "precision", "()I") => Self::Read { operation: op::PRECISION, bits: 0 },
        (BigDecimal, "byteValueExact", "()B") => Self::Read { operation: op::EXACT_LONG, bits: 7 },
        (BigDecimal, "shortValueExact", "()S") => Self::Read { operation: op::EXACT_LONG, bits: 15 },
        (BigDecimal, "intValueExact", "()I") => Self::Read { operation: op::EXACT_LONG, bits: 31 },
        (BigDecimal, "longValueExact", "()J") => Self::Read { operation: op::EXACT_LONG, bits: 63 },
        (BigDecimal, "intValue", "()I") => Self::Read { operation: op::TO_LONG, bits: 31 },
        (BigDecimal, "longValue", "()J") => Self::Read { operation: op::TO_LONG, bits: 63 },
        (BigDecimal, "floatValue", "()F") => Self::Read { operation: op::FLOAT_BITS, bits: 0 },
        (BigDecimal, "doubleValue", "()D") => Self::Read { operation: op::DOUBLE_BITS, bits: 0 },
        (BigDecimal, "unscaledValue", INTEGER) => Self::Unscaled,
        (BigDecimal, "toBigInteger", INTEGER) => Self::Integral { exact: false },
        (BigDecimal, "toBigIntegerExact", INTEGER) => Self::Integral { exact: true },
        (BigDecimal, "add", OPERAND) => Self::Binary(op::ADD),
        (BigDecimal, "subtract", OPERAND) => Self::Binary(op::SUBTRACT),
        (BigDecimal, "multiply", OPERAND) => Self::Binary(op::MULTIPLY),
        (BigDecimal, "divide", OPERAND) => Self::Binary(op::DIVIDE_EXACT),
        (BigDecimal, "divideToIntegralValue", OPERAND) => Self::Binary(op::DIVIDE_INTEGRAL),
        (BigDecimal, "divideAndRemainder", PAIR) => Self::DividePair(true),
        (BigDecimal, "remainder", OPERAND) => Self::DividePair(false),
        (BigDecimal, "divide", "(Ljava/math/BigDecimal;ILjava/math/RoundingMode;)Ljava/math/BigDecimal;") => Self::Divide { scaled: true, legacy: false },
        (BigDecimal, "divide", "(Ljava/math/BigDecimal;II)Ljava/math/BigDecimal;") => Self::Divide { scaled: true, legacy: true },
        (BigDecimal, "divide", "(Ljava/math/BigDecimal;Ljava/math/RoundingMode;)Ljava/math/BigDecimal;") => Self::Divide { scaled: false, legacy: false },
        (BigDecimal, "divide", "(Ljava/math/BigDecimal;I)Ljava/math/BigDecimal;") => Self::Divide { scaled: false, legacy: true },
        (BigDecimal, "negate", DECIMAL) => Self::Unary { operation: op::NEGATE, argument: false },
        (BigDecimal, "abs", DECIMAL) => Self::Unary { operation: op::ABS, argument: false },
        (BigDecimal, "plus", DECIMAL) => Self::Plus,
        (BigDecimal, "plus" | "round", CONTEXT) => Self::RoundContext(name == "round"),
        (BigDecimal, "setScale", SCALE) => Self::Unary { operation: op::SET_SCALE, argument: true },
        (BigDecimal, "setScale", "(ILjava/math/RoundingMode;)Ljava/math/BigDecimal;") => Self::RoundedScale { legacy: false },
        (BigDecimal, "setScale", "(II)Ljava/math/BigDecimal;") => Self::RoundedScale { legacy: true },
        (BigDecimal, "pow", SCALE) => Self::Unary { operation: op::POW, argument: true },
        (BigDecimal, "movePointLeft", SCALE) => Self::Unary { operation: op::MOVE_LEFT, argument: true },
        (BigDecimal, "movePointRight", SCALE) => Self::Unary { operation: op::MOVE_RIGHT, argument: true },
        (BigDecimal, "scaleByPowerOfTen", SCALE) => Self::Unary { operation: op::SCALE_BY_POWER, argument: true },
        (BigDecimal, "stripTrailingZeros", DECIMAL) => Self::Unary { operation: op::STRIP_ZEROES, argument: false },
        (RoundingMode, "values", "()[Ljava/math/RoundingMode;") => Self::RoundingValues,
        (RoundingMode, "valueOf", "(I)Ljava/math/RoundingMode;") => Self::RoundingValueOf { legacy: true },
        (RoundingMode, "valueOf", "(Ljava/lang/String;)Ljava/math/RoundingMode;") => Self::RoundingValueOf { legacy: false },
    }

    pub(super) fn find(class: Class, name: &str, descriptor: &str) -> Option<Self> {
        Self::operation(class, name, descriptor)
    }

    pub(super) fn flags(self) -> u16 {
        PUBLIC
            | match self {
                Self::Value { .. }
                | Self::ValueDouble
                | Self::RoundingValues
                | Self::RoundingValueOf { .. } => STATIC,
                Self::Compare { bridge: true } => BRIDGE | SYNTHETIC,
                _ => 0,
            }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        match self {
            Self::Init(source) => return init(source, false, class, linker, code),
            Self::InitContext(source) => return init_context(source, class, linker, code),
            Self::Context(operation) => return context(operation, class, linker, code),
            Self::Ulp => {
                code.extend([W::I64Const(1), W::Call(linker.import(Import::BigIntegerFromLong))]);
                field(class, 1, 0, code);
                code.push(W::StructNew(class));
            }
            Self::SignedContext(abs) => {
                let decimal = Builtin::Crypto(BigDecimal);
                let sign = virtual_call(decimal, if abs { "abs" } else { "negate" }, DECIMAL, linker)?;
                let plus = virtual_call(decimal, "plus", CONTEXT, linker)?;
                code.extend([W::LocalGet(0), W::Call(sign), W::LocalGet(1), W::Call(plus)]);
            }
            Self::Value { scaled } => value(scaled, class, linker, code),
            Self::ValueDouble => return value_double(linker, code),
            Self::Scale => field(class, 1, 0, code),
            Self::Sign => {
                read_integer(class, int::SIGN, linker, code);
                code.push(W::I32WrapI64);
            }
            Self::Hash => {
                read_integer(class, int::HASH, linker, code);
                code.extend([W::I32WrapI64, W::I32Const(31), W::I32Mul]);
                field(class, 1, 0, code);
                code.push(W::I32Add);
            }
            Self::Equals => {
                code.push(W::LocalGet(1));
                linker.type_test(class, code);
                code.push(W::If(BlockType::Result(ValType::I32)));
                field(class, 1, 0, code);
                field(class, 1, 1, code);
                code.extend([W::I32Eq, W::If(BlockType::Result(ValType::I32))]);
                compare(class, linker, code);
                code.extend([
                    W::I32Eqz,
                    W::Else,
                    W::I32Const(0),
                    W::End,
                    W::Else,
                    W::I32Const(0),
                    W::End,
                ]);
            }
            Self::Compare { bridge } => {
                if bridge {
                    code.extend([
                        W::LocalGet(1),
                        W::RefIsNull,
                        W::I32Eqz,
                        W::If(BlockType::Empty),
                        W::LocalGet(1),
                    ]);
                    linker.type_test(class, code);
                    code.push(W::I32Eqz);
                    fail_if(Builtin::ClassCastException, linker, code);
                    code.push(W::End);
                }
                nonnull(1, linker, code);
                compare(class, linker, code);
            }
            Self::Limit { max } => {
                nonnull(1, linker, code);
                compare(class, linker, code);
                code.extend([
                    W::I32Const(0),
                    if max { W::I32GeS } else { W::I32LeS },
                    W::If(BlockType::Result(PAYLOAD)),
                    W::LocalGet(0),
                    W::Else,
                    W::LocalGet(1),
                    W::End,
                ]);
            }
            Self::Format(mode) => return format(mode, class, linker, code),
            Self::Read { operation, bits } => return read(operation, bits, class, linker, code),
            Self::Plus => code.push(W::LocalGet(0)),
            Self::Unscaled => {
                native(class, code);
                code.push(W::StructNew(instance(BigInteger, linker)));
            }
            Self::Integral { exact } => {
                unary(
                    class,
                    if exact {
                        op::INTEGER_EXACT
                    } else {
                        op::INTEGER
                    },
                    false,
                    linker,
                    code,
                );
                check_status(1, linker, code);
                code.extend([W::Drop, W::StructNew(instance(BigInteger, linker))]);
                return Ok(vec![ValType::I32]);
            }
            Self::Binary(operation) => {
                nonnull(1, linker, code);
                operand(class, 0, code);
                operand(class, 1, code);
                code.extend([
                    W::I32Const(operation),
                    W::Call(linker.import(Import::BigDecimalBinary)),
                ]);
                return result(class, 2, linker, code);
            }
            Self::DividePair(pair) => return divide_pair(pair, false, linker, code),
            Self::ContextPair(pair) => return divide_pair(pair, true, linker, code),
            Self::RoundContext(delegate) => return round_context(delegate, class, linker, code),
            Self::Unary {
                operation,
                argument,
            } => {
                identity(operation, class, linker, code);
                unary(class, operation, argument, linker, code);
                return result(class, if argument { 2 } else { 1 }, linker, code);
            }
            Self::RoundedScale { legacy } => {
                return rounded_scale(legacy, class, linker, code);
            }
            Self::Divide { scaled, legacy } => {
                return divide(scaled, legacy, class, linker, code);
            }
            Self::RoundingValues => super::super::enums::values(ROUNDING, linker, code)?,
            Self::RoundingValueOf { legacy: false } => {
                super::super::enums::value_of(ROUNDING, linker, code);
            }
            Self::RoundingValueOf { legacy: true } => {
                rounding_value_of(class, linker, code);
            }
        }
        Ok(vec![])
    }
}

fn divide_pair<R: Read + Seek>(
    pair: bool,
    context: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let decimal = Builtin::Crypto(BigDecimal);
    let array = linker.classes.load(ARRAY)?;
    code.extend([W::LocalGet(0), W::LocalGet(1)]);
    if context { code.push(W::LocalGet(2)); }
    if pair {
        let quotient = if context { 3 } else { 2 };
        let divide = virtual_call(decimal, "divideToIntegralValue", if context { BINARY_CONTEXT } else { OPERAND }, linker)?;
        let multiply = virtual_call(decimal, "multiply", OPERAND, linker)?;
        let subtract = virtual_call(decimal, "subtract", OPERAND, linker)?;
        code.extend([
            W::Call(divide), W::LocalTee(quotient),
            W::LocalGet(0), W::LocalGet(quotient), W::LocalGet(1),
            W::Call(multiply), W::Call(subtract),
            W::ArrayNewFixed { array_type_index: array, array_size: 2 },
        ]);
        Ok(vec![PAYLOAD])
    } else {
        let divide = virtual_call(decimal, "divideAndRemainder", if context { PAIR_CONTEXT } else { PAIR }, linker)?;
        code.extend([
            W::Call(divide),
            cast(array), W::I32Const(1), W::ArrayGet(array),
        ]);
        Ok(vec![])
    }
}

fn round_context<R: Read + Seek>(
    delegate: bool,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    if delegate {
        let plus = virtual_call(Builtin::Crypto(BigDecimal), "plus", CONTEXT, linker)?;
        code.extend([W::LocalGet(0), W::LocalGet(1), W::Call(plus)]);
        return Ok(vec![]);
    }
    const PRECISION: u32 = 2;
    let context = linker.classes.load_builtin(super::math_context::OWNER);
    let rounding = linker.classes.load_builtin(ROUNDING);
    nonnull(1, linker, code);
    field(context, super::math_context::PRECISION, 1, code);
    code.extend([
        W::LocalTee(PRECISION), W::I32Eqz, W::If(BlockType::Empty),
        W::LocalGet(0), W::Return, W::End,
    ]);
    operand(class, 0, code);
    code.extend([
        W::I32Const(op::PRECISION), W::I32Const(0),
        W::Call(linker.import(Import::BigDecimalRead)),
        W::LocalSet(3), W::LocalSet(4),
    ]);
    // Precision is bounded by the storage of the unscaled coefficient.
    code.extend([
        W::LocalGet(PRECISION), W::I64ExtendI32U, W::LocalGet(3),
        W::I64GeU, W::If(BlockType::Empty), W::LocalGet(0), W::Return, W::End,
    ]);
    operand(class, 0, code);
    field(context, super::math_context::ROUNDING, 1, code);
    code.extend([
        cast(rounding),
        W::StructGet { struct_type_index: rounding, field_index: 1 },
        W::I32Const(op::ROUND_CONTEXT), W::I32Add, W::LocalGet(PRECISION),
        W::Call(linker.import(Import::BigDecimalUnary)),
    ]);
    let result_locals = result(class, 4, linker, code)?;
    Ok([ValType::I32, ValType::I64].into_iter().chain(result_locals).collect())
}

fn validate_rounding<R: Read + Seek>(
    local: u32,
    message: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.extend([
        W::LocalGet(local),
        W::I32Const(op::Rounding::NAMES.len() as i32),
        W::I32GeU,
        W::If(BlockType::Empty),
    ]);
    raise(Builtin::IllegalArgumentException, message, linker, code);
    code.push(W::End);
}

fn rounding_value_of<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    validate_rounding(0, "argument out of range", linker, code);
    code.push(W::Call(linker.initialize(class)));
    for (ordinal, name) in op::Rounding::NAMES.into_iter().enumerate() {
        let constant = linker.object_constant(ROUNDING, name).index;
        code.extend([
            W::LocalGet(0),
            W::I32Const(ordinal as i32),
            W::I32Eq,
            W::If(BlockType::Empty),
            W::GlobalGet(constant),
            W::Return,
            W::End,
        ]);
    }
    code.push(W::Unreachable);
}

fn rounded_scale<R: Read + Seek>(
    legacy: bool,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    check_rounding(legacy, 2, linker, code);
    identity(op::SET_SCALE, class, linker, code);
    operand(class, 0, code);
    code.push(W::I32Const(op::SET_SCALE_WITH_ROUNDING));
    rounding_ordinal(legacy, 2, linker, code);
    code.extend([
        W::I32Add,
        W::LocalGet(1),
        W::Call(linker.import(Import::BigDecimalUnary)),
    ]);
    result(class, 3, linker, code)
}

fn divide<R: Read + Seek>(
    scaled: bool,
    legacy: bool,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let mode = 2 + u32::from(scaled);
    check_rounding(legacy, mode, linker, code);
    nonnull(1, linker, code);
    operand(class, 0, code);
    operand(class, 1, code);
    if scaled {
        code.push(W::LocalGet(2));
    } else {
        field(class, 1, 0, code);
    }
    rounding_ordinal(legacy, mode, linker, code);
    code.push(W::Call(linker.import(Import::BigDecimalDivide)));
    result(class, mode + 1, linker, code)
}

fn check_rounding<R: Read + Seek>(
    legacy: bool,
    local: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    if legacy {
        validate_rounding(local, "Invalid rounding mode", linker, code);
    } else {
        nonnull(local, linker, code);
    }
}

fn rounding_ordinal<R: Read + Seek>(
    legacy: bool,
    local: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    if legacy {
        code.push(W::LocalGet(local));
    } else {
        let parent = linker.classes.load_builtin(Builtin::Enum);
        field(parent, 1, local, code);
    }
}

fn init_context<R: Read + Seek>(
    source: Source, class: u32, linker: &mut Linker<R>, code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let mc = match source {
        Source::BigInt { scaled: true } => 3,
        Source::Chars { range: true } => 4,
        _ => 2,
    };
    let mut locals = init(source, true, class, linker, code)?;
    let temp = mc + 1 + locals.len() as u32;
    nonnull(mc, linker, code);
    operand(class, 0, code);
    let context = linker.classes.load_builtin(super::math_context::OWNER);
    let rounding = linker.classes.load_builtin(ROUNDING);
    field(context, super::math_context::ROUNDING, mc, code);
    code.extend([
        cast(rounding), W::StructGet { struct_type_index: rounding, field_index: 1 },
        W::I32Const(op::ROUND_CONTEXT), W::I32Add,
    ]);
    field(context, super::math_context::PRECISION, mc, code);
    code.push(W::Call(linker.import(Import::BigDecimalUnary)));
    check_status(temp, linker, code);
    code.extend([W::LocalSet(temp), W::LocalSet(temp + 1)]);
    set_field(class, 0, [W::LocalGet(temp + 1)], code);
    set_field(class, 1, [W::LocalGet(temp)], code);
    locals.extend([ValType::I32, EXTERN]);
    Ok(locals)
}

fn context<R: Read + Seek>(
    operation: i32, class: u32, linker: &mut Linker<R>, code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let mc = if operation == op::SQRT { 1 } else { 2 };
    nonnull(mc, linker, code);
    operand(class, 0, code);
    if matches!(operation, op::POWER | op::SQRT) {
        native(class, code);
        code.push(if operation == op::POWER { W::LocalGet(1) } else { W::I32Const(0) });
    } else {
        nonnull(1, linker, code);
        operand(class, 1, code);
    }
    code.push(W::I32Const(operation));
    let context = linker.classes.load_builtin(super::math_context::OWNER);
    let rounding = linker.classes.load_builtin(ROUNDING);
    field(context, super::math_context::PRECISION, mc, code);
    field(context, super::math_context::ROUNDING, mc, code);
    code.extend([
        cast(rounding), W::StructGet { struct_type_index: rounding, field_index: 1 },
        W::Call(linker.import(Import::BigDecimalContext)),
    ]);
    result(class, mc + 1, linker, code)
}

fn init<R: Read + Seek>(
    source: Source,
    context: bool,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let temp = 2 + u32::from(context);
    match source {
        Source::Int | Source::Long => {
            code.push(W::LocalGet(1));
            if matches!(source, Source::Int) {
                code.push(W::I64ExtendI32S);
            }
            code.extend([
                W::Call(linker.import(Import::BigIntegerFromLong)),
                W::LocalSet(temp),
            ]);
            set_field(class, 0, [W::LocalGet(temp)], code);
            Ok(vec![EXTERN])
        }
        Source::BigInt { scaled } => {
            nonnull(1, linker, code);
            let temporary = temp + u32::from(scaled);
            super::big_integer::local_value(1, linker, code);
            code.push(W::LocalSet(temporary));
            set_field(class, 0, [W::LocalGet(temporary)], code);
            if scaled {
                set_field(class, 1, [W::LocalGet(2)], code);
            }
            Ok(vec![EXTERN])
        }
        Source::ExactDouble => {
            code.extend([
                W::LocalGet(1),
                W::I64ReinterpretF64,
                W::Call(linker.import(Import::BigDecimalExactDouble)),
                W::LocalSet(temp + 1),
                W::LocalTee(temp),
                W::RefIsNull,
                W::If(BlockType::Empty),
            ]);
            raise(NUMBER_FORMAT, "Infinite or NaN", linker, code);
            code.push(W::End);
            set_field(class, 0, [W::LocalGet(temp)], code);
            set_field(class, 1, [W::LocalGet(temp + 1)], code);
            Ok(vec![EXTERN, ValType::I32])
        }
        Source::String | Source::Chars { .. } => {
            let chars = linker.classes.load("[C")?;
            nonnull(1, linker, code);
            let range = matches!(source, Source::Chars { range: true });
            let output = temp + 2 * u32::from(range);
            if matches!(source, Source::String) {
                code.extend(standard::text(1, linker.runtime_string(), chars));
            } else {
                code.extend([W::LocalGet(1), cast(chars)]);
            }
            parse(range, output, linker, code);
            set_field(class, 0, [W::LocalGet(output)], code);
            set_field(class, 1, [W::LocalGet(output + 1)], code);
            Ok(parse_locals(chars))
        }
    }
}

fn chars_ref(chars: u32) -> ValType {
    ValType::Ref(wasm_encoder::RefType {
        nullable: true,
        heap_type: HeapType::Concrete(chars),
    })
}

fn parse_locals(chars: u32) -> Vec<ValType> {
    vec![
        EXTERN,
        ValType::I32,
        ValType::Ref(wasm_encoder::RefType {
            nullable: true,
            heap_type: HeapType::Abstract {
                shared: false,
                ty: AbstractHeapType::Array,
            },
        }),
        chars_ref(chars),
        PAYLOAD,
    ]
}

// Keep a typed copy of the input to derive its length and to build the exception message.
fn parse<R: Read + Seek>(
    range: bool,
    output: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let input = output + 3;
    let message = output + 2;
    code.extend([W::LocalTee(input), W::RefAsNonNull]);
    if range {
        code.extend([W::LocalGet(2), W::LocalGet(3)]);
    } else {
        code.extend([W::I32Const(0), W::LocalGet(input), W::ArrayLen]);
    }
    code.extend([
        W::I32Const(i32::from(linker.classes.target_release())),
        W::Call(linker.import(Import::BigDecimalParse)),
        W::LocalSet(message),
        W::LocalSet(output + 1),
        W::LocalTee(output),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(message),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        W::RefNull(NULL_REF),
        W::Else,
        W::LocalGet(message),
    ]);
    // Wasm's structural String field requires a concrete char-array type.
    let chars = linker.classes.load("[C").expect("built-in char array");
    code.extend([
        cast(chars),
        W::StructNew(linker.runtime_string()),
        W::End,
        W::LocalSet(message + 2),
    ]);
    let exception = linker.exception(NUMBER_FORMAT);
    exceptions::throw_new_with_message(exception, W::LocalGet(message + 2), code);
    code.push(W::End);
}

fn value<R: Read + Seek>(
    scaled: bool,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    if scaled {
        code.extend([W::LocalGet(1), W::I32Eqz, W::If(BlockType::Empty)]);
    }
    let constants = if linker.classes.target_release() >= 19 {
        &[(0, "ZERO"), (1, "ONE"), (2, "TWO"), (10, "TEN")][..]
    } else {
        &[(0, "ZERO"), (1, "ONE"), (10, "TEN")][..]
    };
    for &(number, name) in constants {
        code.extend([
            W::LocalGet(0),
            W::I64Const(number),
            W::I64Eq,
            W::If(BlockType::Empty),
        ]);
        constant(class, name, linker, code);
        code.extend([W::Return, W::End]);
    }
    if scaled {
        code.push(W::End);
    }
    code.extend([
        W::LocalGet(0),
        W::Call(linker.import(Import::BigIntegerFromLong)),
        if scaled {
            W::LocalGet(1)
        } else {
            W::I32Const(0)
        },
        W::StructNew(class),
    ]);
}

fn value_double<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let chars = linker.classes.load("[C")?;
    let release = linker.classes.target_release();
    if release >= 25 {
        code.extend([
            W::LocalGet(0),
            W::I64ReinterpretF64,
            W::I64Const(0x7ff0000000000000),
            W::I64And,
            W::I64Const(0x7ff0000000000000),
            W::I64Eq,
            W::If(BlockType::Empty),
        ]);
        raise(NUMBER_FORMAT, "Infinite or NaN", linker, code);
        code.push(W::End);
    }
    let formatter = if release <= 17 {
        Import::FormatLegacyFloating
    } else {
        Import::FormatFloating
    };
    code.extend([
        W::ArrayNewFixed {
            array_type_index: chars,
            array_size: 0,
        },
        W::LocalGet(0),
        W::I64ReinterpretF64,
        W::I32Const(1),
        W::Call(linker.import(formatter)),
        cast(chars),
    ]);
    parse(false, 1, linker, code);
    code.extend([
        W::LocalGet(1),
        W::LocalGet(2),
        W::StructNew(instance(BigDecimal, linker)),
    ]);
    Ok(parse_locals(chars))
}

fn constant<R: Read + Seek>(
    class: u32,
    name: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let index = linker
        .object_constant(Builtin::Crypto(BigDecimal), name)
        .index;
    code.extend([W::Call(linker.initialize(class)), W::GlobalGet(index)]);
}

fn identity<R: Read + Seek>(
    operation: i32,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    match operation {
        op::ABS | op::STRIP_ZEROES => {
            read_integer(class, int::SIGN, linker, code);
            if operation == op::ABS {
                code.extend([
                    W::I64Const(0),
                    W::I64GeS,
                    W::If(BlockType::Empty),
                    W::LocalGet(0),
                ]);
            } else {
                code.extend([W::I64Eqz, W::If(BlockType::Empty)]);
                constant(class, "ZERO", linker, code);
            }
        }
        op::MOVE_LEFT | op::MOVE_RIGHT => {
            // A negative scale still has to be normalized, even for a zero shift.
            field(class, 1, 0, code);
            code.extend([
                W::I32Const(0),
                W::I32GeS,
                W::LocalGet(1),
                W::I32Eqz,
                W::I32And,
                W::If(BlockType::Empty),
                W::LocalGet(0),
            ]);
        }
        op::SET_SCALE => {
            field(class, 1, 0, code);
            code.extend([
                W::LocalGet(1),
                W::I32Eq,
                W::If(BlockType::Empty),
                W::LocalGet(0),
            ]);
        }
        _ => return,
    }
    code.extend([W::Return, W::End]);
}

fn operand(class: u32, local: u32, code: &mut Vec<W<'static>>) {
    field(class, 0, local, code);
    code.push(W::RefAsNonNull);
    field(class, 1, local, code);
}

fn compare<R: Read + Seek>(class: u32, linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    operand(class, 0, code);
    operand(class, 1, code);
    code.push(W::Call(linker.import(Import::BigDecimalCompare)));
}

fn read_integer<R: Read + Seek>(
    class: u32,
    operation: i32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    native(class, code);
    code.extend([
        W::I32Const(operation),
        W::I32Const(0),
        W::Call(linker.import(Import::BigIntegerRead)),
    ]);
}

fn format<R: Read + Seek>(
    mode: i32,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let chars = linker.classes.load("[C")?;
    operand(class, 0, code);
    code.extend([
        W::I32Const(mode),
        W::ArrayNewFixed {
            array_type_index: chars,
            array_size: 0,
        },
        W::Call(linker.import(Import::BigDecimalRender)),
        W::RefCastNullable(HeapType::Concrete(chars)),
        W::LocalTee(1),
        W::RefIsNull,
    ]);
    fail_if(Builtin::OutOfMemoryError, linker, code);
    code.extend([W::LocalGet(1), W::StructNew(linker.runtime_string())]);
    Ok(vec![chars_ref(chars)])
}

pub(super) fn read<R: Read + Seek>(
    operation: i32,
    bits: i32,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    operand(class, 0, code);
    code.extend([
        W::I32Const(operation),
        W::I32Const(bits),
        W::Call(linker.import(Import::BigDecimalRead)),
        W::LocalSet(2),
    ]);
    if operation == op::EXACT_LONG && bits == 63 {
        // Only inspect the digit count after failure. The existing import
        // preserves the original numeric ABI and leaves success allocation-free.
        code.extend([
            W::LocalTee(1),
            W::I32Const(op::OVERFLOW),
            W::I32Eq,
            W::If(BlockType::Empty),
        ]);
        operand(class, 0, code);
        code.extend([
            W::I32Const(op::PRECISION),
            W::I32Const(0),
            W::Call(linker.import(Import::BigDecimalRead)),
            W::LocalSet(2),
            W::Drop,
            W::LocalGet(2),
        ]);
        field(class, 1, 0, code);
        code.extend([
            W::I64ExtendI32S,
            W::I64Sub,
            W::I64Const(19),
            W::I64Eq,
            W::If(BlockType::Empty),
            W::Call(linker.decimal_overflow(true)),
            W::Else,
            W::Call(linker.decimal_overflow(false)),
            W::End,
            W::Unreachable,
            W::End,
            W::LocalGet(1),
        ]);
    }
    check_status(1, linker, code);
    code.push(W::LocalGet(2));
    match operation {
        op::DOUBLE_BITS => code.push(W::F64ReinterpretI64),
        op::FLOAT_BITS => code.extend([W::I32WrapI64, W::F32ReinterpretI32]),
        _ if bits != 63 => code.push(W::I32WrapI64),
        _ => {}
    }
    Ok(vec![ValType::I32, ValType::I64])
}

fn unary<R: Read + Seek>(
    class: u32,
    operation: i32,
    argument: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    operand(class, 0, code);
    code.extend([
        W::I32Const(operation),
        if argument {
            W::LocalGet(1)
        } else {
            W::I32Const(0)
        },
        W::Call(linker.import(Import::BigDecimalUnary)),
    ]);
}

fn result<R: Read + Seek>(
    class: u32,
    local: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    check_status(local, linker, code);
    code.push(W::StructNew(class));
    Ok(vec![ValType::I32])
}

fn check_status<R: Read + Seek>(local: u32, linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    code.push(W::LocalTee(local));
    code.push(W::If(BlockType::Empty));
    for (status, message) in [
        (op::ROUNDING, "Rounding necessary"),
        (op::OVERFLOW, "Overflow"),
        (op::UNDERFLOW, "Underflow"),
        (op::INVALID_OPERATION, "Invalid operation"),
        (op::DIVISION_IMPOSSIBLE, "Division impossible"),
        (op::NEGATIVE_SQRT, "Attempted square root of negative BigDecimal"),
        (op::INEXACT_SQRT, "Computed square root not exact."),
        (op::DIVIDE_BY_ZERO, "/ by zero"),
        (op::BIG_DIVIDE_BY_ZERO, "BigInteger divide by zero"),
        (op::EXACT_DIVIDE_BY_ZERO, "Division by zero"),
        (op::UNDEFINED_DIVISION, "Division undefined"),
        (
            op::NON_TERMINATING_DIVISION,
            "Non-terminating decimal expansion; no exact representable decimal result.",
        ),
    ] {
        code.extend([
            W::LocalGet(local),
            W::I32Const(status),
            W::I32Eq,
            W::If(BlockType::Empty),
        ]);
        raise(ARITHMETIC, message, linker, code);
        code.push(W::End);
    }
    raise(
        ARITHMETIC,
        "BigInteger would overflow supported range",
        linker,
        code,
    );
    code.push(W::End);
}

fn raise<R: Read + Seek>(
    class: Builtin,
    message: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let message = concat::word(message, linker);
    exceptions::throw_new_with_message(linker.exception(class), W::Call(message), code);
}
