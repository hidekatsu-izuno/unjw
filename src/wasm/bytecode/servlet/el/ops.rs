//! EL runtime operator evaluation: arithmetic, equality, comparison, negation,
//! emptiness, and numeric/boolean helpers on ElEval.
use super::{dynamic::*, *};
use crate::wasm::bytecode::{
    Value,
    boxing::Primitive,
    concat::word,
    crypto::Class::{BigDecimal, BigInteger, Comparable, RoundingMode},
};

const EVAL_CLS: Builtin = Builtin::Servlet(ElEval);
const INDEX_CLS: Builtin = Builtin::Servlet(ElIndex);
const STR: Builtin = Builtin::String;
const BD: Builtin = Builtin::Crypto(BigDecimal);
const BI: Builtin = Builtin::Crypto(BigInteger);
const RM: Builtin = Builtin::Crypto(RoundingMode);
const COMP: Builtin = Builtin::Crypto(Comparable);

#[derive(Clone, Copy, PartialEq, Eq)]
pub(in super::super) enum Action {
    ToBool,
    IsFloat,
    ToBigDecimal,
    ToBigInteger,
    EvalNeg,
    EvalEmpty,
    EvalArith,
    CompareNumbers,
    EvalEq,
    EvalCompare,
}

fn is_type<R: Read + Seek>(local: u32, ty: Builtin, l: &mut Linker<R>, c: &mut Vec<W<'static>>) {
    c.extend([
        W::LocalGet(local),
        W::RefTestNonNull(HeapType::Concrete(l.classes.load_builtin(ty))),
    ]);
}

fn either_type<R: Read + Seek>(
    a: u32,
    b: u32,
    ty: Builtin,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) {
    is_type(a, ty, l, c);
    is_type(b, ty, l, c);
    c.push(W::I32Or);
}

fn long_arg<R: Read + Seek>(class: u32, l: &mut Linker<R>) -> Result<u32> {
    static_call(class, INDEX_CLS, "longArgument", "(Ljava/lang/Object;)J", l)
}

fn double_arg<R: Read + Seek>(class: u32, l: &mut Linker<R>) -> Result<u32> {
    static_call(class, INDEX_CLS, "doubleArgument", "(Ljava/lang/Object;)D", l)
}

fn call_eval<R: Read + Seek>(
    class: u32,
    name: &str,
    desc: &str,
    l: &mut Linker<R>,
) -> Result<u32> {
    static_call(class, EVAL_CLS, name, desc, l)
}

fn emit_big_arith<R: Read + Seek>(
    ty: Builtin,
    desc: &str,
    op_local: u32,
    a_local: u32,
    b_local: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let add = virtual_call(ty, "add", desc, l)?;
    let sub = virtual_call(ty, "subtract", desc, l)?;
    let mul = virtual_call(ty, "multiply", desc, l)?;
    c.extend([
        W::LocalGet(op_local),
        W::I32Const(NODE_ADD),
        W::I32Eq,
        W::If(BlockType::Empty),
        W::LocalGet(a_local),
        W::LocalGet(b_local),
        W::Call(add),
        W::Return,
        W::End,
        W::LocalGet(op_local),
        W::I32Const(NODE_SUB),
        W::I32Eq,
        W::If(BlockType::Empty),
        W::LocalGet(a_local),
        W::LocalGet(b_local),
        W::Call(sub),
        W::Return,
        W::End,
        W::LocalGet(a_local),
        W::LocalGet(b_local),
        W::Call(mul),
        W::Return,
    ]);
    Ok(())
}

impl Action {
    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        l: &mut Linker<R>,
        c: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        use self::Action::*;
        match self {
            ToBool => {
                // static toBool(Object val, ELContext ctx) -> Z
                c.extend([
                    W::LocalGet(1),
                    W::LocalGet(0),
                    W::Call(l.primitive_mirror(Primitive::Boolean).1),
                    W::Call(virtual_call(
                        CONTEXT,
                        "convertToType",
                        "(Ljava/lang/Object;Ljava/lang/Class;)Ljava/lang/Object;",
                        l,
                    )?),
                    W::Call(virtual_call(
                        Builtin::Wrapper(Primitive::Boolean),
                        "booleanValue",
                        "()Z",
                        l,
                    )?),
                ]);
            }
            IsFloat => {
                // static isFloat(Object val) -> Z
                is_type(0, Builtin::Wrapper(Primitive::Double), l, c);
                is_type(0, Builtin::Wrapper(Primitive::Float), l, c);
                c.extend([
                    W::I32Or,
                    W::If(BlockType::Empty),
                    W::I32Const(1),
                    W::Return,
                    W::End,
                ]);
                is_type(0, STR, l, c);
                let index_of = virtual_call(STR, "indexOf", "(I)I", l)?;
                c.extend([
                    W::If(BlockType::Empty),
                    W::LocalGet(0),
                    W::I32Const(46), // '.'
                    W::Call(index_of),
                    W::I32Const(0),
                    W::I32GeS,
                    W::LocalGet(0),
                    W::I32Const(101), // 'e'
                    W::Call(index_of),
                    W::I32Const(0),
                    W::I32GeS,
                    W::I32Or,
                    W::LocalGet(0),
                    W::I32Const(69), // 'E'
                    W::Call(index_of),
                    W::I32Const(0),
                    W::I32GeS,
                    W::I32Or,
                    W::Return,
                    W::End,
                    W::I32Const(0),
                ]);
            }
            ToBigDecimal => return super::coercion::large_argument(class, BD, l, c),
            ToBigInteger => return super::coercion::large_argument(class, BI, l, c),
            EvalNeg => {
                // static evalNeg(Object val) -> Object
                let long_box = static_call(
                    class,
                    Builtin::Wrapper(Primitive::Long),
                    "valueOf",
                    "(J)Ljava/lang/Long;",
                    l,
                )?;
                let double_box = static_call(
                    class,
                    Builtin::Wrapper(Primitive::Double),
                    "valueOf",
                    "(D)Ljava/lang/Double;",
                    l,
                )?;
                c.extend([
                    W::LocalGet(0),
                    W::RefIsNull,
                    W::If(BlockType::Empty),
                    W::I64Const(0),
                    W::Call(long_box),
                    W::Return,
                    W::End,
                ]);
                is_type(0, BD, l, c);
                c.extend([
                    W::If(BlockType::Empty),
                    W::LocalGet(0),
                    W::Call(virtual_call(BD, "negate", "()Ljava/math/BigDecimal;", l)?),
                    W::Return,
                    W::End,
                ]);
                is_type(0, BI, l, c);
                c.extend([
                    W::If(BlockType::Empty),
                    W::LocalGet(0),
                    W::Call(virtual_call(BI, "negate", "()Ljava/math/BigInteger;", l)?),
                    W::Return,
                    W::End,
                ]);
                is_type(0, Builtin::Wrapper(Primitive::Double), l, c);
                c.extend([
                    W::If(BlockType::Empty),
                    W::LocalGet(0),
                    W::Call(virtual_call(Builtin::Number, "doubleValue", "()D", l)?),
                    W::F64Neg,
                    W::Call(double_box),
                    W::Return,
                    W::End,
                ]);
                is_type(0, Builtin::Wrapper(Primitive::Float), l, c);
                c.extend([
                    W::If(BlockType::Empty),
                    W::LocalGet(0),
                    W::Call(virtual_call(Builtin::Number, "floatValue", "()F", l)?),
                    W::F32Neg,
                    W::Call(static_call(
                        class,
                        Builtin::Wrapper(Primitive::Float),
                        "valueOf",
                        "(F)Ljava/lang/Float;",
                        l,
                    )?),
                    W::Return,
                    W::End,
                ]);
                is_type(0, Builtin::Wrapper(Primitive::Long), l, c);
                c.extend([
                    W::If(BlockType::Empty),
                    W::I64Const(0),
                    W::LocalGet(0),
                    W::Call(virtual_call(Builtin::Number, "longValue", "()J", l)?),
                    W::I64Sub,
                    W::Call(long_box),
                    W::Return,
                    W::End,
                ]);
                is_type(0, Builtin::Wrapper(Primitive::Int), l, c);
                c.extend([
                    W::If(BlockType::Empty),
                    W::I32Const(0),
                    W::LocalGet(0),
                    W::Call(virtual_call(Builtin::Number, "intValue", "()I", l)?),
                    W::I32Sub,
                    W::Call(static_call(
                        class,
                        Builtin::Wrapper(Primitive::Int),
                        "valueOf",
                        "(I)Ljava/lang/Integer;",
                        l,
                    )?),
                    W::Return,
                    W::End,
                ]);
                is_type(0, Builtin::Wrapper(Primitive::Short), l, c);
                c.extend([
                    W::If(BlockType::Empty),
                    W::I32Const(0),
                    W::LocalGet(0),
                    W::Call(virtual_call(Builtin::Number, "shortValue", "()S", l)?),
                    W::I32Sub,
                    W::I32Extend16S,
                    W::Call(static_call(
                        class,
                        Builtin::Wrapper(Primitive::Short),
                        "valueOf",
                        "(S)Ljava/lang/Short;",
                        l,
                    )?),
                    W::Return,
                    W::End,
                ]);
                is_type(0, Builtin::Wrapper(Primitive::Byte), l, c);
                c.extend([
                    W::If(BlockType::Empty),
                    W::I32Const(0),
                    W::LocalGet(0),
                    W::Call(virtual_call(Builtin::Number, "byteValue", "()B", l)?),
                    W::I32Sub,
                    W::I32Extend8S,
                    W::Call(static_call(
                        class,
                        Builtin::Wrapper(Primitive::Byte),
                        "valueOf",
                        "(B)Ljava/lang/Byte;",
                        l,
                    )?),
                    W::Return,
                    W::End,
                ]);
                is_type(0, STR, l, c);
                c.extend([
                    W::If(BlockType::Empty),
                    W::LocalGet(0),
                    W::Call(call_eval(class, "isFloat", "(Ljava/lang/Object;)Z", l)?),
                    W::If(BlockType::Empty),
                    W::LocalGet(0),
                    W::Call(double_arg(class, l)?),
                    W::F64Neg,
                    W::Call(double_box),
                    W::Return,
                    W::End,
                    W::I64Const(0),
                    W::LocalGet(0),
                    W::Call(long_arg(class, l)?),
                    W::I64Sub,
                    W::Call(long_box),
                    W::Return,
                    W::End,
                ]);
                exceptions::throw_new_with_message(
                    l.exception(Builtin::Servlet(ElException)),
                    W::Call(word("Cannot negate value", l)),
                    c,
                );
            }
            EvalEmpty => {
                // static evalEmpty(Object val) -> Z
                c.extend([
                    W::LocalGet(0),
                    W::RefIsNull,
                    W::If(BlockType::Empty),
                    W::I32Const(1),
                    W::Return,
                    W::End,
                ]);
                for kind in [STR, Builtin::Collections(C::Collection), MAP] {
                    let ty = l.classes.load_builtin(kind);
                    c.push(W::LocalGet(0));
                    l.type_test(ty, c);
                    c.extend([
                        W::If(BlockType::Empty),
                        W::LocalGet(0),
                        W::Call(virtual_call(kind, "isEmpty", "()Z", l)?),
                        W::Return,
                        W::End,
                    ]);
                }
                // Only reference arrays implement Object[]. Check the
                // Java type before reading the Wasm array length directly.
                let objects = l.classes.load("[Ljava/lang/Object;")?;
                c.push(W::LocalGet(0));
                l.type_test(objects, c);
                c.extend([
                    W::If(BlockType::Empty),
                    W::LocalGet(0),
                    W::RefCastNonNull(crate::wasm::bytecode::arrays::ARRAY_HEAP),
                    W::ArrayLen,
                    W::I32Eqz,
                    W::Return,
                    W::End,
                    W::I32Const(0),
                ]);
            }
            EvalArith => {
                // static evalArith(int op, Object left, Object right) -> Object
                // locals: 3=a (PAYLOAD), 4=b (PAYLOAD)
                let long_box = static_call(
                    class,
                    Builtin::Wrapper(Primitive::Long),
                    "valueOf",
                    "(J)Ljava/lang/Long;",
                    l,
                )?;
                let double_box = static_call(
                    class,
                    Builtin::Wrapper(Primitive::Double),
                    "valueOf",
                    "(D)Ljava/lang/Double;",
                    l,
                )?;
                let to_bd = call_eval(class, "toBigDecimal", "(Ljava/lang/Object;)Ljava/math/BigDecimal;", l)?;
                let to_bi = call_eval(class, "toBigInteger", "(Ljava/lang/Object;)Ljava/math/BigInteger;", l)?;
                let is_flt = call_eval(class, "isFloat", "(Ljava/lang/Object;)Z", l)?;
                let to_l = long_arg(class, l)?;
                let to_d = double_arg(class, l)?;
                // Both null -> 0L
                c.extend([
                    W::LocalGet(1),
                    W::RefIsNull,
                    W::LocalGet(2),
                    W::RefIsNull,
                    W::I32And,
                    W::If(BlockType::Empty),
                    W::I64Const(0),
                    W::Call(long_box),
                    W::Return,
                    W::End,
                ]);
                // Division
                c.extend([
                    W::LocalGet(0),
                    W::I32Const(NODE_DIV),
                    W::I32Eq,
                    W::If(BlockType::Empty),
                ]);
                either_type(1, 2, BD, l, c);
                either_type(1, 2, BI, l, c);
                c.extend([
                    W::I32Or,
                    W::If(BlockType::Empty),
                    W::LocalGet(1),
                    W::Call(to_bd),
                    W::LocalGet(2),
                    W::Call(to_bd),
                    W::Call(word("HALF_UP", l)),
                    W::Call(static_call(
                        class,
                        RM,
                        "valueOf",
                        "(Ljava/lang/String;)Ljava/math/RoundingMode;",
                        l,
                    )?),
                    W::Call(virtual_call(
                        BD,
                        "divide",
                        "(Ljava/math/BigDecimal;Ljava/math/RoundingMode;)Ljava/math/BigDecimal;",
                        l,
                    )?),
                    W::Return,
                    W::End,
                    W::LocalGet(1),
                    W::Call(to_d),
                    W::LocalGet(2),
                    W::Call(to_d),
                    W::F64Div,
                    W::Call(double_box),
                    W::Return,
                    W::End,
                ]);
                // Remainder / Mod
                c.extend([
                    W::LocalGet(0),
                    W::I32Const(NODE_MOD),
                    W::I32Eq,
                    W::If(BlockType::Empty),
                ]);
                either_type(1, 2, BD, l, c);
                c.extend([
                    W::LocalGet(1),
                    W::Call(is_flt),
                    W::I32Or,
                    W::LocalGet(2),
                    W::Call(is_flt),
                    W::I32Or,
                    W::If(BlockType::Empty),
                    W::LocalGet(1),
                    W::Call(to_d),
                    W::LocalGet(2),
                    W::Call(to_d),
                    W::Call(l.floating_remainder(Value::Double)),
                    W::Call(double_box),
                    W::Return,
                    W::End,
                ]);
                either_type(1, 2, BI, l, c);
                c.extend([
                    W::If(BlockType::Empty),
                    W::LocalGet(1),
                    W::Call(to_bi),
                    W::LocalGet(2),
                    W::Call(to_bi),
                    W::Call(virtual_call(
                        BI,
                        "remainder",
                        "(Ljava/math/BigInteger;)Ljava/math/BigInteger;",
                        l,
                    )?),
                    W::Return,
                    W::End,
                    W::LocalGet(1),
                    W::Call(to_l),
                    W::LocalGet(2),
                    W::Call(to_l),
                    W::Call(l.checked_long_remainder()),
                    W::Call(long_box),
                    W::Return,
                    W::End,
                ]);
                // Add / Sub / Mul: BigDecimal
                either_type(1, 2, BD, l, c);
                c.extend([
                    W::If(BlockType::Empty),
                    W::LocalGet(1),
                    W::Call(to_bd),
                    W::LocalSet(3),
                    W::LocalGet(2),
                    W::Call(to_bd),
                    W::LocalSet(4),
                ]);
                emit_big_arith(BD, "(Ljava/math/BigDecimal;)Ljava/math/BigDecimal;", 0, 3, 4, l, c)?;
                c.push(W::End);
                // Float / Double (or float + BigInteger -> BigDecimal)
                c.extend([
                    W::LocalGet(1),
                    W::Call(is_flt),
                    W::LocalGet(2),
                    W::Call(is_flt),
                    W::I32Or,
                    W::If(BlockType::Empty),
                ]);
                either_type(1, 2, BI, l, c);
                c.extend([
                    W::If(BlockType::Empty),
                    W::LocalGet(1),
                    W::Call(to_bd),
                    W::LocalSet(3),
                    W::LocalGet(2),
                    W::Call(to_bd),
                    W::LocalSet(4),
                ]);
                emit_big_arith(BD, "(Ljava/math/BigDecimal;)Ljava/math/BigDecimal;", 0, 3, 4, l, c)?;
                c.extend([
                    W::End,
                    W::LocalGet(0),
                    W::I32Const(NODE_ADD),
                    W::I32Eq,
                    W::If(BlockType::Empty),
                    W::LocalGet(1),
                    W::Call(to_d),
                    W::LocalGet(2),
                    W::Call(to_d),
                    W::F64Add,
                    W::Call(double_box),
                    W::Return,
                    W::End,
                    W::LocalGet(0),
                    W::I32Const(NODE_SUB),
                    W::I32Eq,
                    W::If(BlockType::Empty),
                    W::LocalGet(1),
                    W::Call(to_d),
                    W::LocalGet(2),
                    W::Call(to_d),
                    W::F64Sub,
                    W::Call(double_box),
                    W::Return,
                    W::End,
                    W::LocalGet(1),
                    W::Call(to_d),
                    W::LocalGet(2),
                    W::Call(to_d),
                    W::F64Mul,
                    W::Call(double_box),
                    W::Return,
                    W::End,
                ]);
                // BigInteger
                either_type(1, 2, BI, l, c);
                c.extend([
                    W::If(BlockType::Empty),
                    W::LocalGet(1),
                    W::Call(to_bi),
                    W::LocalSet(3),
                    W::LocalGet(2),
                    W::Call(to_bi),
                    W::LocalSet(4),
                ]);
                emit_big_arith(BI, "(Ljava/math/BigInteger;)Ljava/math/BigInteger;", 0, 3, 4, l, c)?;
                c.push(W::End);
                // Long
                c.extend([
                    W::LocalGet(0),
                    W::I32Const(NODE_ADD),
                    W::I32Eq,
                    W::If(BlockType::Empty),
                    W::LocalGet(1),
                    W::Call(to_l),
                    W::LocalGet(2),
                    W::Call(to_l),
                    W::I64Add,
                    W::Call(long_box),
                    W::Return,
                    W::End,
                    W::LocalGet(0),
                    W::I32Const(NODE_SUB),
                    W::I32Eq,
                    W::If(BlockType::Empty),
                    W::LocalGet(1),
                    W::Call(to_l),
                    W::LocalGet(2),
                    W::Call(to_l),
                    W::I64Sub,
                    W::Call(long_box),
                    W::Return,
                    W::End,
                    W::LocalGet(1),
                    W::Call(to_l),
                    W::LocalGet(2),
                    W::Call(to_l),
                    W::I64Mul,
                    W::Call(long_box),
                ]);
                return Ok(vec![PAYLOAD, PAYLOAD]);
            }
            CompareNumbers => compare_numbers(class, l, c)?,
            EvalEq => {
                // static evalEq(Object a, Object b, ELContext ctx) -> Z
                let to_bd = call_eval(class, "toBigDecimal", "(Ljava/lang/Object;)Ljava/math/BigDecimal;", l)?;
                let to_bi = call_eval(class, "toBigInteger", "(Ljava/lang/Object;)Ljava/math/BigInteger;", l)?;
                let to_l = long_arg(class, l)?;
                let to_d = double_arg(class, l)?;
                let to_b = call_eval(class, "toBool", "(Ljava/lang/Object;Ljakarta/el/ELContext;)Z", l)?;
                let obj_eq = virtual_call(Builtin::Object, "equals", "(Ljava/lang/Object;)Z", l)?;
                let convert = virtual_call(
                    CONTEXT,
                    "convertToType",
                    "(Ljava/lang/Object;Ljava/lang/Class;)Ljava/lang/Object;",
                    l,
                )?;
                let str_ty = l.classes.load_builtin(STR);
                let str_mirror = l.class_mirror(str_ty).1;
                c.extend([
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::RefEq,
                    W::If(BlockType::Empty),
                    W::I32Const(1),
                    W::Return,
                    W::End,
                    W::LocalGet(0),
                    W::RefIsNull,
                    W::LocalGet(1),
                    W::RefIsNull,
                    W::I32Or,
                    W::If(BlockType::Empty),
                    W::I32Const(0),
                    W::Return,
                    W::End,
                ]);
                either_type(0, 1, BD, l, c);
                c.extend([
                    W::If(BlockType::Empty),
                    W::LocalGet(0),
                    W::Call(to_bd),
                    W::LocalGet(1),
                    W::Call(to_bd),
                    W::Call(virtual_call(BD, "compareTo", "(Ljava/math/BigDecimal;)I", l)?),
                    W::I32Eqz,
                    W::Return,
                    W::End,
                ]);
                either_type(0, 1, Builtin::Wrapper(Primitive::Double), l, c);
                either_type(0, 1, Builtin::Wrapper(Primitive::Float), l, c);
                c.extend([
                    W::I32Or,
                    W::If(BlockType::Empty),
                    W::LocalGet(0),
                    W::Call(to_d),
                    W::LocalGet(1),
                    W::Call(to_d),
                    W::F64Eq,
                    W::Return,
                    W::End,
                ]);
                either_type(0, 1, BI, l, c);
                c.extend([
                    W::If(BlockType::Empty),
                    W::LocalGet(0),
                    W::Call(to_bi),
                    W::LocalGet(1),
                    W::Call(to_bi),
                    W::Call(virtual_call(BI, "compareTo", "(Ljava/math/BigInteger;)I", l)?),
                    W::I32Eqz,
                    W::Return,
                    W::End,
                ]);
                either_type(0, 1, Builtin::Number, l, c);
                either_type(0, 1, Builtin::Wrapper(Primitive::Char), l, c);
                c.extend([
                    W::I32Or,
                    W::If(BlockType::Empty),
                    W::LocalGet(0),
                    W::Call(to_l),
                    W::LocalGet(1),
                    W::Call(to_l),
                    W::I64Eq,
                    W::Return,
                    W::End,
                ]);
                either_type(0, 1, Builtin::Wrapper(Primitive::Boolean), l, c);
                c.extend([
                    W::If(BlockType::Empty),
                    W::LocalGet(0),
                    W::LocalGet(2),
                    W::Call(to_b),
                    W::LocalGet(1),
                    W::LocalGet(2),
                    W::Call(to_b),
                    W::I32Eq,
                    W::Return,
                    W::End,
                ]);
                // EL 1.9.2 asks the context to convert the other operand.
                // This preserves custom resolvers and rejects unknown names.
                for (value, other) in [(0, 1), (1, 0)] {
                    is_type(value, Builtin::Enum, l, c);
                    c.extend([
                        W::If(BlockType::Empty),
                        W::LocalGet(value),
                        W::LocalGet(2),
                        W::LocalGet(other),
                        W::LocalGet(value),
                        W::Call(virtual_call(Builtin::Enum, "getDeclaringClass", "()Ljava/lang/Class;", l)?),
                        W::Call(convert),
                        W::RefEq,
                        W::Return,
                        W::End,
                    ]);
                }
                // String
                either_type(0, 1, STR, l, c);
                c.extend([
                    W::If(BlockType::Empty),
                    W::LocalGet(2),
                    W::LocalGet(0),
                    W::Call(str_mirror),
                    W::Call(convert),
                    W::LocalGet(2),
                    W::LocalGet(1),
                    W::Call(str_mirror),
                    W::Call(convert),
                    W::Call(obj_eq),
                    W::Return,
                    W::End,
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::Call(obj_eq),
                ]);
            }
            EvalCompare => {
                // static evalCompare(Object a, Object b, ELContext ctx) -> I
                // locals: 3=da (F64), 4=db (F64), 5=la (I64), 6=lb (I64), 7=right comparison
                let to_bd = call_eval(class, "toBigDecimal", "(Ljava/lang/Object;)Ljava/math/BigDecimal;", l)?;
                let to_bi = call_eval(class, "toBigInteger", "(Ljava/lang/Object;)Ljava/math/BigInteger;", l)?;
                let to_l = long_arg(class, l)?;
                let to_d = double_arg(class, l)?;
                let convert = virtual_call(
                    CONTEXT,
                    "convertToType",
                    "(Ljava/lang/Object;Ljava/lang/Class;)Ljava/lang/Object;",
                    l,
                )?;
                let str_ty = l.classes.load_builtin(STR);
                let str_mirror = l.class_mirror(str_ty).1;
                let comp_ty = l.classes.load_builtin(COMP);
                let comp_mirror = l.class_mirror(comp_ty).1;
                let is_instance =
                    virtual_call(Builtin::Class, "isInstance", "(Ljava/lang/Object;)Z", l)?;
                c.extend([
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::RefEq,
                    W::If(BlockType::Empty),
                    W::I32Const(0),
                    W::Return,
                    W::End,
                ]);
                either_type(0, 1, BD, l, c);
                c.extend([
                    W::If(BlockType::Empty),
                    W::LocalGet(0),
                    W::Call(to_bd),
                    W::LocalGet(1),
                    W::Call(to_bd),
                    W::Call(virtual_call(BD, "compareTo", "(Ljava/math/BigDecimal;)I", l)?),
                    W::Return,
                    W::End,
                ]);
                either_type(0, 1, Builtin::Wrapper(Primitive::Double), l, c);
                either_type(0, 1, Builtin::Wrapper(Primitive::Float), l, c);
                c.extend([
                    W::I32Or,
                    W::If(BlockType::Empty),
                    W::LocalGet(0),
                    W::Call(to_d),
                    W::LocalSet(3),
                    W::LocalGet(1),
                    W::Call(to_d),
                    W::LocalSet(4),
                    W::LocalGet(3),
                    W::LocalGet(4),
                    W::F64Lt,
                    W::If(BlockType::Empty),
                    W::I32Const(-1),
                    W::Return,
                    W::End,
                    W::LocalGet(3),
                    W::LocalGet(4),
                    W::F64Gt,
                    W::If(BlockType::Empty),
                    W::I32Const(1),
                    W::Return,
                    W::End,
                    W::I32Const(0),
                    W::Return,
                    W::End,
                ]);
                either_type(0, 1, BI, l, c);
                c.extend([
                    W::If(BlockType::Empty),
                    W::LocalGet(0),
                    W::Call(to_bi),
                    W::LocalGet(1),
                    W::Call(to_bi),
                    W::Call(virtual_call(BI, "compareTo", "(Ljava/math/BigInteger;)I", l)?),
                    W::Return,
                    W::End,
                ]);
                either_type(0, 1, Builtin::Number, l, c);
                either_type(0, 1, Builtin::Wrapper(Primitive::Char), l, c);
                c.extend([
                    W::I32Or,
                    W::If(BlockType::Empty),
                    W::LocalGet(0),
                    W::Call(to_l),
                    W::LocalSet(5),
                    W::LocalGet(1),
                    W::Call(to_l),
                    W::LocalSet(6),
                    W::LocalGet(5),
                    W::LocalGet(6),
                    W::I64LtS,
                    W::If(BlockType::Empty),
                    W::I32Const(-1),
                    W::Return,
                    W::End,
                    W::LocalGet(5),
                    W::LocalGet(6),
                    W::I64GtS,
                    W::If(BlockType::Empty),
                    W::I32Const(1),
                    W::Return,
                    W::End,
                    W::I32Const(0),
                    W::Return,
                    W::End,
                ]);
                either_type(0, 1, STR, l, c);
                c.extend([
                    W::If(BlockType::Empty),
                    W::LocalGet(2),
                    W::LocalGet(0),
                    W::Call(str_mirror),
                    W::Call(convert),
                    W::LocalGet(2),
                    W::LocalGet(1),
                    W::Call(str_mirror),
                    W::Call(convert),
                    W::Call(virtual_call(STR, "compareTo", "(Ljava/lang/String;)I", l)?),
                    W::Return,
                    W::End,
                    // Comparable
                    W::Call(comp_mirror),
                    W::LocalGet(0),
                    W::Call(is_instance),
                    W::If(BlockType::Empty),
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::Call(virtual_call(COMP, "compareTo", "(Ljava/lang/Object;)I", l)?),
                    W::Return,
                    W::End,
                    W::Call(comp_mirror),
                    W::LocalGet(1),
                    W::Call(is_instance),
                    W::If(BlockType::Empty),
                    // Reverse the sign without negating Integer.MIN_VALUE.
                    W::LocalGet(1),
                    W::LocalGet(0),
                    W::Call(virtual_call(COMP, "compareTo", "(Ljava/lang/Object;)I", l)?),
                    W::LocalTee(7),
                    W::I32Const(0),
                    W::I32LtS,
                    W::LocalGet(7),
                    W::I32Const(0),
                    W::I32GtS,
                    W::I32Sub,
                    W::Return,
                    W::End,
                ]);
                exceptions::throw_new_with_message(
                    l.exception(Builtin::Servlet(ElException)),
                    W::Call(word("Cannot compare values", l)),
                    c,
                );
                return Ok(vec![ValType::F64, ValType::F64, ValType::I64, ValType::I64, ValType::I32]);
            }
        }
        Ok(vec![])
    }
}

// Validation templates compare non-null operands without an ELContext.
// The third argument distinguishes equality from ordering for BigDecimal.
fn compare_numbers<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    is_type(0, STR, l, c);
    is_type(1, STR, l, c);
    c.extend([
        W::I32And,
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::LocalGet(1),
        W::Call(virtual_call(STR, "compareTo", "(Ljava/lang/String;)I", l)?),
        W::Return,
        W::End,
    ]);
    either_type(0, 1, BD, l, c);
    let decimal = call_eval(class, "toBigDecimal", "(Ljava/lang/Object;)Ljava/math/BigDecimal;", l)?;
    c.extend([
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::Call(decimal),
        W::LocalSet(0),
        W::LocalGet(1),
        W::Call(decimal),
        W::LocalSet(1),
        W::LocalGet(2),
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::LocalGet(1),
        W::Call(virtual_call(BD, "equals", "(Ljava/lang/Object;)Z", l)?),
        W::I32Eqz,
        W::Return,
        W::End,
        W::LocalGet(0),
        W::LocalGet(1),
        W::Call(virtual_call(BD, "compareTo", "(Ljava/math/BigDecimal;)I", l)?),
        W::Return,
        W::End,
    ]);
    let double = double_arg(class, l)?;
    either_type(0, 1, Builtin::Wrapper(Primitive::Double), l, c);
    either_type(0, 1, Builtin::Wrapper(Primitive::Float), l, c);
    c.extend([
        W::I32Or,
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::Call(double),
        W::LocalGet(1),
        W::Call(double),
        W::Call(static_call(class, Builtin::Wrapper(Primitive::Double), "compare", "(DD)I", l)?),
        W::Return,
        W::End,
    ]);
    let integer = call_eval(class, "toBigInteger", "(Ljava/lang/Object;)Ljava/math/BigInteger;", l)?;
    either_type(0, 1, BI, l, c);
    let long = long_arg(class, l)?;
    c.extend([
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::Call(integer),
        W::LocalGet(1),
        W::Call(integer),
        W::Call(virtual_call(BI, "compareTo", "(Ljava/math/BigInteger;)I", l)?),
        W::Return,
        W::End,
        W::LocalGet(0),
        W::Call(long),
        W::LocalGet(1),
        W::Call(long),
        W::Call(static_call(class, Builtin::Wrapper(Primitive::Long), "compare", "(JJ)I", l)?),
    ]);
    Ok(())
}
