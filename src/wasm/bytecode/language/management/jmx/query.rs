//! Local JMX expression trees. Their operands remain Java references so that
//! application QueryExp and ValueExp implementations participate in evaluation.
use super::{Class, Class::*, builtin};
use crate::{
    java::classfile::{ABSTRACT, PROTECTED, PUBLIC, STATIC},
    wasm::bytecode::{
        Value,
        boxing::Primitive as P,
        collections,
        concat::word,
        documents::{cast, field, throw, virtual_call as call, virtual_call_from},
        exceptions::{self, Builtin, PAYLOAD},
        instant::static_call,
        link::Linker,
        threads::local::Class as ThreadLocal,
    },
};
use W::*;
use anyhow::Result;
use std::io::{Read, Seek};
use wasm_encoder::{BlockType, HeapType, Instruction as W, ValType};
use crate::wasm::bytecode::{Code, NIL};
const E: BlockType = BlockType::Empty;
const S: Builtin = Builtin::String;
const SERVER: Builtin = builtin(ServerConnection);
const TEXT: &str = "()Ljava/lang/String;";
const GET_SERVER: &str = "()Ljavax/management/MBeanServer;";
const SET_SERVER: &str = "(Ljavax/management/MBeanServer;)V";
const PRED: &str = "(Ljavax/management/ObjectName;)Z";
const VAL: &str = "(Ljavax/management/ObjectName;)Ljavax/management/ValueExp;";
const ATTR: &str = "(Ljavax/management/ObjectName;)Ljava/lang/Object;";
const COMPARE: &str =
    "(Ljavax/management/ValueExp;Ljavax/management/ValueExp;)Ljavax/management/QueryExp;";
const ARITH: &str =
    "(Ljavax/management/ValueExp;Ljavax/management/ValueExp;)Ljavax/management/ValueExp;";
const MATCH: &str = "(Ljavax/management/AttributeValueExp;Ljavax/management/StringValueExp;)Ljavax/management/QueryExp;";
const JOIN: &str =
    "(Ljavax/management/QueryExp;Ljavax/management/QueryExp;)Ljavax/management/QueryExp;";
const CONCAT: &str = "(Ljava/lang/String;)Ljava/lang/String;";
const GT: i32 = 0;
const LT: i32 = 1;
const GE: i32 = 2;
const LE: i32 = 3;
const EQ: i32 = 4;
const BETWEEN: i32 = 5;
const IN: i32 = 6;
const AND: i32 = 7;
const OR: i32 = 8;
const NOT: i32 = 9;
const INSTANCE: i32 = 10;
const START: i32 = 11;
const END: i32 = 12;
const ANY: i32 = 13;
const GLOB: i32 = 14;

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Empty,
    Abstract,
    Context(bool),
    Init,
    Get,
    Identity,
    StringText,
    AttrText,
    Attribute,
    ApplyAttr,
    String,
    Number(Option<P>),
    Attr(u8),
    Make(i32, u32),
    Binary(i32),
    Test,
    Calculate,
    ArithmeticText,
    ScalarText,
}
impl Method {
    runtime_methods! {
        [pub(super) fn] class,name,descriptor=>Self;
        (QueryApi | QueryEval | StringExp | AttributeExp,"<init>","()V")=>Self::Empty,
        (QueryEval,"getMBeanServer",GET_SERVER)=>Self::Context(false),
        (QueryEval,"setMBeanServer",SET_SERVER)=>Self::Context(true),
        (StringExp | AttributeExp,"<init>","(Ljava/lang/String;)V")=>Self::Init,
        (StringExp | AttributeExp,"setMBeanServer",SET_SERVER)=>Self::Empty,
        (ValueExp,"setMBeanServer",SET_SERVER)=>Self::Abstract,
        (ValueExp,"apply",VAL)=>Self::Abstract,
        (StringExp,"getValue",TEXT)=>Self::Get,
        (StringExp,"toString",TEXT)=>Self::StringText,
        (ScalarExp | TruthExp,"toString",TEXT)=>Self::ScalarText,
        (StringExp | ScalarExp | TruthExp,"apply",VAL)=>Self::Identity,
        (AttributeExp,"getAttributeName",TEXT)=>Self::Get,
        (AttributeExp,"getAttribute",ATTR)=>Self::Attribute,
        (AttributeExp,"toString",TEXT)=>Self::AttrText,
        (AttributeExp,"apply",VAL)=>Self::ApplyAttr,
        (RelationalExp | PredicateExp,"apply",PRED)=>Self::Test,
        (ArithmeticExp,"apply",VAL)=>Self::Calculate,
        (ArithmeticExp,"toString",TEXT)=>Self::ArithmeticText,
        (QueryApi,"attr","(Ljava/lang/String;)Ljavax/management/AttributeValueExp;")=>Self::Attr(1),
        (QueryApi,"attr","(Ljava/lang/String;Ljava/lang/String;)Ljavax/management/AttributeValueExp;")=>Self::Attr(2),
        (QueryApi,"classattr","()Ljavax/management/AttributeValueExp;")=>Self::Attr(0),
        (QueryApi,"value","(Ljava/lang/String;)Ljavax/management/StringValueExp;")=>Self::String,
        (QueryApi,"value","(Ljava/lang/Number;)Ljavax/management/ValueExp;")=>Self::Number(None),
        (QueryApi,"value","(I)Ljavax/management/ValueExp;")=>Self::Number(Some(P::Int)),
        (QueryApi,"value","(J)Ljavax/management/ValueExp;")=>Self::Number(Some(P::Long)),
        (QueryApi,"value","(F)Ljavax/management/ValueExp;")=>Self::Number(Some(P::Float)),
        (QueryApi,"value","(D)Ljavax/management/ValueExp;")=>Self::Number(Some(P::Double)),
        (QueryApi,"value","(Z)Ljavax/management/ValueExp;")=>Self::Number(Some(P::Boolean)),
        (QueryApi,"and",JOIN)=>Self::Make(AND,2),
        (QueryApi,"or",JOIN)=>Self::Make(OR,2),
        (QueryApi,"not","(Ljavax/management/QueryExp;)Ljavax/management/QueryExp;")=>Self::Make(NOT,1),
        (QueryApi,"isInstanceOf","(Ljavax/management/StringValueExp;)Ljavax/management/QueryExp;")=>Self::Make(INSTANCE,1),
        (QueryApi,"gt",COMPARE)=>Self::Make(GT,2),
        (QueryApi,"lt",COMPARE)=>Self::Make(LT,2),
        (QueryApi,"geq",COMPARE)=>Self::Make(GE,2),
        (QueryApi,"leq",COMPARE)=>Self::Make(LE,2),
        (QueryApi,"eq",COMPARE)=>Self::Make(EQ,2),
        (QueryApi,"between","(Ljavax/management/ValueExp;Ljavax/management/ValueExp;Ljavax/management/ValueExp;)Ljavax/management/QueryExp;")=>Self::Make(BETWEEN,3),
        (QueryApi,"in","(Ljavax/management/ValueExp;[Ljavax/management/ValueExp;)Ljavax/management/QueryExp;")=>Self::Make(IN,2),
        (QueryApi,"match",MATCH)=>Self::Make(GLOB,2),
        (QueryApi,"initialSubString",MATCH)=>Self::Make(START,2),
        (QueryApi,"finalSubString",MATCH)=>Self::Make(END,2),
        (QueryApi,"anySubString",MATCH)=>Self::Make(ANY,2),
        (QueryApi,"plus",ARITH)=>Self::Binary(0),
        (QueryApi,"minus",ARITH)=>Self::Binary(1),
        (QueryApi,"times",ARITH)=>Self::Binary(2),
        (QueryApi,"div",ARITH)=>Self::Binary(3),
    }
    pub(super) fn flags(self) -> u16 {
        match self {
            Self::Abstract => PUBLIC | ABSTRACT,
            Self::Context(false)
            | Self::Attr(_)
            | Self::String
            | Self::Number(_)
            | Self::Make(..)
            | Self::Binary(_) => PUBLIC | STATIC,
            Self::Attribute => PROTECTED,
            _ => PUBLIC,
        }
    }
    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        l: &mut Linker<R>,
        c: &mut Code,
    ) -> Result<Vec<ValType>> {
        match self {
            Self::Abstract => c.push(Unreachable),
            Self::Empty => {}
            Self::Context(set) => return context(class, set, l, c),
            Self::Init => c.extend([
                LocalGet(0),
                cast(class),
                LocalGet(1),
                StructSet {
                    struct_type_index: class,
                    field_index: 0,
                },
            ]),
            Self::Get => field(class, 0, 0, c),
            Self::Identity => c.push(LocalGet(0)),
            Self::ScalarText => {
                field(class, 0, 0, c);
                c.push(Call(call(Builtin::Object, "toString", TEXT, l)?));
            }
            Self::StringText => {
                let concat = call(S, "concat", CONCAT, l)?;
                c.push(Call(word("'", l)));
                field(class, 0, 0, c);
                c.extend([
                    Call(word("'", l)),
                    Call(word("''", l)),
                    Call(call(
                        S,
                        "replace",
                        "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Ljava/lang/String;",
                        l,
                    )?),
                    Call(concat),
                    Call(word("'", l)),
                    Call(concat),
                ]);
            }
            Self::AttrText => {
                field(class, 1, 0, c);
                c.extend([RefIsNull, If(E)]);
                field(class, 0, 0, c);
                c.extend([Return, End]);
                field(class, 1, 0, c);
                let concat = call(S, "concat", CONCAT, l)?;
                c.extend([Call(word(".", l)), Call(concat)]);
                field(class, 0, 0, c);
                c.push(Call(concat));
            }
            Self::Attribute => {
                exceptions::open_catch(c);
                c.extend([
                    Call(current(class, l)?),
                    LocalTee(2),
                    RefIsNull,
                    If(E),
                    NIL,
                    Return,
                    End,
                    LocalGet(2),
                    LocalGet(1),
                ]);
                field(class, 0, 0, c);
                c.extend([
                    Call(call(
                        SERVER,
                        "getAttribute",
                        "(Ljavax/management/ObjectName;Ljava/lang/String;)Ljava/lang/Object;",
                        l,
                    )?),
                    Return,
                ]);
                exceptions::close_catch(c);
                c.extend([Drop, NIL]);
                return Ok(vec![PAYLOAD]);
            }
            Self::ApplyAttr => return attribute(class, l, c),
            Self::String => c.extend([
                LocalGet(0),
                StructNew(l.builtin_instance(builtin(StringExp))),
            ]),
            Self::Number(p) => {
                c.push(LocalGet(0));
                if let Some(p) = p {
                    let value = match p {
                        P::Int => {
                            c.push(I64ExtendI32S);
                            P::Long
                        }
                        P::Float => {
                            c.push(F64PromoteF32);
                            P::Double
                        }
                        _ => p,
                    };
                    c.push(Call(l.wrapper_factory(value)));
                }
                c.push(StructNew(l.builtin_instance(builtin(
                    if p == Some(P::Boolean) {
                        TruthExp
                    } else {
                        ScalarExp
                    },
                ))));
            }
            Self::Attr(n) => {
                c.extend([
                    if n == 0 {
                        Call(word("Class", l))
                    } else {
                        LocalGet(u32::from(n) - 1)
                    },
                    if n == 2 { LocalGet(0) } else { NIL },
                    StructNew(l.builtin_instance(builtin(match n {
                        0 => ClassExp,
                        2 => QualifiedExp,
                        _ => AttributeExp,
                    }))),
                ]);
            }
            Self::Make(op @ GT..=EQ, n) => tree(op, n, RelationalExp, l, c),
            Self::Make(op, n) => tree(op, n, PredicateExp, l, c),
            Self::Binary(op) => tree(op, 2, ArithmeticExp, l, c),
            Self::Test => return predicate(class, l, c),
            Self::Calculate => return arithmetic(class, l, c),
            Self::ArithmeticText => return arithmetic_text(class, l, c),
        }
        Ok(vec![])
    }
}

fn tree<R: Read + Seek>(op: i32, n: u32, kind: Class, l: &mut Linker<R>, c: &mut Code) {
    c.push(I32Const(op));
    for i in 0..3 {
        c.push(if i < n { LocalGet(i) } else { NIL });
    }
    c.push(StructNew(l.builtin_instance(builtin(kind))));
}

pub(super) fn current<R: Read + Seek>(class: u32, l: &mut Linker<R>) -> Result<u32> {
    static_call(class, builtin(QueryEval), "getMBeanServer", GET_SERVER, l)
}

fn context<R: Read + Seek>(
    class: u32,
    set: bool,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let tl = Builtin::ThreadLocal(ThreadLocal::Inheritable);
    let (id, ctor) = collections::constructor(class, tl, "()V", l)?;
    let slot = if let Some(slot) = l.jmx_query_server {
        slot
    } else {
        let slot = l.builtin_global("javax/management/QueryEval/server", Value::Ref(id));
        l.jmx_query_server = Some(slot);
        slot
    };
    c.extend([
        GlobalGet(slot),
        RefIsNull,
        If(E),
        StructNewDefault(id),
        GlobalSet(slot),
        GlobalGet(slot),
        Call(ctor),
        End,
        GlobalGet(slot),
    ]);
    let base = Builtin::ThreadLocal(ThreadLocal::ThreadLocal);
    if set {
        c.extend([
            LocalGet(1),
            Call(call(base, "set", "(Ljava/lang/Object;)V", l)?),
        ]);
    } else {
        c.push(Call(call(base, "get", "()Ljava/lang/Object;", l)?));
    }
    Ok(vec![])
}

fn attribute<R: Read + Seek>(class: u32, l: &mut Linker<R>, c: &mut Code) -> Result<Vec<ValType>> {
    c.push(LocalGet(0));
    let class_attr = l.classes.load_builtin(builtin(ClassExp));
    l.type_test(class_attr, c);
    field(class, 1, 0, c);
    c.extend([
        RefIsNull,
        I32Eqz,
        I32Or,
        If(E),
        Call(current(class, l)?),
        LocalTee(2),
        RefIsNull,
        If(E),
    ]);
    throw(builtin(BadAttributeValue), l, c);
    c.extend([
        End,
        LocalGet(2),
        LocalGet(1),
        Call(call(
            SERVER,
            "getObjectInstance",
            "(Ljavax/management/ObjectName;)Ljavax/management/ObjectInstance;",
            l,
        )?),
        Call(call(builtin(Instance), "getClassName", TEXT, l)?),
        LocalSet(2),
    ]);
    c.push(LocalGet(0));
    l.type_test(class_attr, c);
    c.extend([
        If(E),
        LocalGet(2),
        StructNew(l.builtin_instance(builtin(StringExp))),
        Return,
        End,
        LocalGet(2),
    ]);
    field(class, 1, 0, c);
    c.extend([Call(l.string_equals()), I32Eqz, If(E)]);
    throw(builtin(InvalidApplication), l, c);
    c.extend([
        End,
        End,
        LocalGet(0),
        LocalGet(1),
        Call(virtual_call_from(
            class,
            builtin(AttributeExp),
            "getAttribute",
            ATTR,
            l,
        )?),
        LocalSet(2),
    ]);
    for (target, wrapper) in [
        (S, StringExp),
        (Builtin::Number, ScalarExp),
        (Builtin::Wrapper(P::Boolean), TruthExp),
    ] {
        let ty = l.classes.load_builtin(target);
        c.extend([
            LocalGet(2),
            RefTestNonNull(HeapType::Concrete(ty)),
            If(E),
            LocalGet(2),
            StructNew(l.builtin_instance(builtin(wrapper))),
            Return,
            End,
        ]);
    }
    throw(builtin(BadAttributeValue), l, c);
    Ok(vec![PAYLOAD])
}

// Locals shared by both tree interpreters. Slots 3..=5 hold unwrapped values.
const OP: u32 = 2;
const LEFT: u32 = 3;
const RIGHT: u32 = 4;
const HIGH: u32 = 5;
fn is(op: i32, c: &mut Code) {
    c.extend([LocalGet(OP), I32Const(op), I32Eq, If(E)]);
}

fn test<R: Read + Seek>(slot: u32, target: Builtin, l: &mut Linker<R>, c: &mut Code) {
    let ty = l.classes.load_builtin(target);
    c.extend([LocalGet(slot), RefTestNonNull(HeapType::Concrete(ty))]);
}

fn require<R: Read + Seek>(slot: u32, target: Builtin, l: &mut Linker<R>, c: &mut Code) {
    test(slot, target, l, c);
    c.extend([I32Eqz, If(E)]);
    throw(Builtin::ClassCastException, l, c);
    c.push(End);
}

fn evaluate<R: Read + Seek>(slot: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    c.extend([
        LocalGet(1),
        Call(call(builtin(ValueExp), "apply", VAL, l)?),
        LocalSet(slot),
    ]);
    // Keep each cast guarded. A custom ValueExp can return a value of a
    // different kind and that must raise a Java exception, never a GC trap.
    c.push(Block(E));
    for kind in [StringExp, TruthExp, ScalarExp] {
        test(slot, builtin(kind), l, c);
        c.push(If(E));
        field(l.classes.load_builtin(builtin(kind)), 0, slot, c);
        c.extend([LocalSet(slot), Br(1), End]);
    }
    throw(Builtin::ClassCastException, l, c);
    c.push(End);
    Ok(())
}

fn integral<R: Read + Seek>(l: &mut Linker<R>, c: &mut Code) {
    test(LEFT, Builtin::Wrapper(P::Long), l, c);
    test(LEFT, Builtin::Wrapper(P::Int), l, c);
    c.push(I32Or);
}
// Query factories store +, -, *, / as 0..3, so the high bit gives precedence.
// Preserve grouping on the right even for equal precedence (floating point).
fn arithmetic_text<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    const CHILD: u32 = 1;
    const RENDERED: u32 = 3;
    const PREFIX: u32 = 4;
    let text = call(Builtin::Object, "toString", TEXT, l)?;
    let concat = call(S, "concat", CONCAT, l)?;
    field(class, 0, 0, c);
    c.push(LocalSet(OP));
    for index in [1, 2] {
        field(class, index, 0, c);
        c.extend([LocalTee(CHILD), Call(text), LocalSet(RENDERED)]);
        test(CHILD, builtin(ArithmeticExp), l, c);
        c.push(If(E));
        field(class, 0, CHILD, c);
        c.extend([
            I32Const(1),
            I32ShrU,
            LocalGet(OP),
            I32Const(1),
            I32ShrU,
            if index == 1 { I32LtU } else { I32LeU },
            If(E),
            Call(word("(", l)),
            LocalGet(RENDERED),
            Call(concat),
            Call(word(")", l)),
            Call(concat),
            LocalSet(RENDERED),
            End,
            End,
        ]);
        if index == 1 {
            for (op, symbol) in [" + ", " - ", " * ", " / "].into_iter().enumerate() {
                is(op as i32, c);
                c.extend([
                    LocalGet(RENDERED),
                    Call(word(symbol, l)),
                    Call(concat),
                    LocalSet(PREFIX),
                    End,
                ]);
            }
        }
    }
    c.extend([LocalGet(PREFIX), LocalGet(RENDERED), Call(concat)]);
    Ok(vec![PAYLOAD, ValType::I32, PAYLOAD, PAYLOAD])
}

fn arithmetic<R: Read + Seek>(class: u32, l: &mut Linker<R>, c: &mut Code) -> Result<Vec<ValType>> {
    field(class, 0, 0, c);
    c.push(LocalSet(OP));
    for (idx, local) in [(1, LEFT), (2, RIGHT)] {
        field(class, idx, 0, c);
        evaluate(local, l, c)?;
    }
    test(LEFT, S, l, c);
    c.push(If(E));
    require(RIGHT, S, l, c);
    is(0, c);
    c.extend([
        LocalGet(LEFT),
        LocalGet(RIGHT),
        Call(call(S, "concat", CONCAT, l)?),
        StructNew(l.builtin_instance(builtin(StringExp))),
        Return,
        End,
    ]);
    throw(builtin(BadStringOperation), l, c);
    c.push(End);
    require(LEFT, Builtin::Number, l, c);
    require(RIGHT, Builtin::Number, l, c);
    integral(l, c);
    c.push(If(E));
    for (p, name, desc, ops) in [
        (
            P::Long,
            "longValue",
            "()J",
            [I64Add, I64Sub, I64Mul, I64DivS],
        ),
        (
            P::Double,
            "doubleValue",
            "()D",
            [F64Add, F64Sub, F64Mul, F64Div],
        ),
    ] {
        let read = call(Builtin::Number, name, desc, l)?;
        for (i, op) in ops.into_iter().enumerate() {
            is(i as i32, c);
            if p == P::Long && i == 3 {
                c.extend([LocalGet(RIGHT), Call(read), I64Eqz, If(E)]);
                throw(Builtin::ArithmeticException, l, c);
                c.extend([
                    End,
                    LocalGet(LEFT),
                    Call(read),
                    I64Const(i64::MIN),
                    I64Eq,
                    LocalGet(RIGHT),
                    Call(read),
                    I64Const(-1),
                    I64Eq,
                    I32And,
                    If(BlockType::Result(ValType::I64)),
                    I64Const(i64::MIN),
                    Else,
                ]);
            }
            c.extend([LocalGet(LEFT), Call(read), LocalGet(RIGHT), Call(read), op]);
            if p == P::Long && i == 3 {
                c.push(End);
            }
            c.extend([
                Call(l.wrapper_factory(p)),
                StructNew(l.builtin_instance(builtin(ScalarExp))),
                Return,
                End,
            ]);
        }
        if p == P::Long {
            c.push(Else);
        }
    }
    c.extend([End, Unreachable]);
    Ok(vec![ValType::I32, PAYLOAD, PAYLOAD])
}

fn compare<R: Read + Seek>(rhs: u32, op: i32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let result = BlockType::Result(ValType::I32);
    let kind = if op == IN { EQ } else { op } as usize;
    test(LEFT, S, l, c);
    c.push(If(result));
    require(rhs, S, l, c);
    c.extend([
        LocalGet(LEFT),
        LocalGet(rhs),
        Call(call(S, "compareTo", "(Ljava/lang/String;)I", l)?),
        I32Const(0),
        [I32GtS, I32LtS, I32GeS, I32LeS, I32Eq][kind].clone(),
        Else,
    ]);
    let boolean = Builtin::Wrapper(P::Boolean);
    test(LEFT, boolean, l, c);
    c.push(If(result));
    require(rhs, boolean, l, c);
    let bool_get = call(boolean, "booleanValue", "()Z", l)?;
    c.extend([
        LocalGet(LEFT),
        Call(bool_get),
        LocalGet(rhs),
        Call(bool_get),
        [I32GtS, I32LtS, I32GeS, I32LeS, I32Eq][kind].clone(),
        Else,
    ]);
    require(LEFT, Builtin::Number, l, c);
    require(rhs, Builtin::Number, l, c);
    if op != IN {
        integral(l, c);
        let get = call(Builtin::Number, "longValue", "()J", l)?;
        c.extend([
            If(result),
            LocalGet(LEFT),
            Call(get),
            LocalGet(rhs),
            Call(get),
            [I64GtS, I64LtS, I64GeS, I64LeS, I64Eq][kind].clone(),
            Else,
        ]);
    }
    let get = call(Builtin::Number, "doubleValue", "()D", l)?;
    c.extend([
        LocalGet(LEFT),
        Call(get),
        LocalGet(rhs),
        Call(get),
        [F64Gt, F64Lt, F64Ge, F64Le, F64Eq][kind].clone(),
    ]);
    if op != IN {
        c.push(End);
    }
    c.extend([End, End]);
    Ok(())
}

fn predicate<R: Read + Seek>(class: u32, l: &mut Linker<R>, c: &mut Code) -> Result<Vec<ValType>> {
    field(class, 0, 0, c);
    c.push(LocalSet(OP));
    let apply = call(builtin(Query), "apply", PRED, l)?;
    for op in [AND, OR, NOT] {
        is(op, c);
        field(class, 1, 0, c);
        c.extend([LocalGet(1), Call(apply)]);
        if op == NOT {
            c.push(I32Eqz);
        } else {
            if op == AND {
                c.push(I32Eqz);
            }
            c.extend([If(E), I32Const(i32::from(op == OR)), Return, End]);
            field(class, 2, 0, c);
            c.extend([LocalGet(1), Call(apply)]);
        }
        c.extend([Return, End]);
    }
    field(class, 1, 0, c);
    evaluate(LEFT, l, c)?;
    is(INSTANCE, c);
    require(LEFT, S, l, c);
    c.extend([
        Call(current(class, l)?),
        LocalGet(1),
        LocalGet(LEFT),
        Call(call(
            SERVER,
            "isInstanceOf",
            "(Ljavax/management/ObjectName;Ljava/lang/String;)Z",
            l,
        )?),
        Return,
        End,
    ]);
    field(class, 2, 0, c);
    c.push(LocalSet(7));
    is(IN, c);
    let array = l.classes.load("[Ljavax/management/ValueExp;")?;
    c.extend([
        LocalGet(7),
        RefIsNull,
        If(E),
        I32Const(0),
        Return,
        End,
        Block(E),
        Loop(E),
        LocalGet(6),
        LocalGet(7),
        cast(array),
        ArrayLen,
        I32GeU,
        BrIf(1),
        LocalGet(7),
        cast(array),
        LocalGet(6),
        ArrayGet(array),
    ]);
    evaluate(RIGHT, l, c)?;
    compare(RIGHT, IN, l, c)?;
    c.extend([
        If(E),
        I32Const(1),
        Return,
        End,
        LocalGet(6),
        I32Const(1),
        I32Add,
        LocalSet(6),
        Br(0),
        End,
        End,
        I32Const(0),
        Return,
        End,
    ]);
    c.push(LocalGet(7));
    evaluate(RIGHT, l, c)?;
    for op in [EQ, GT, LT, GE, LE] {
        is(op, c);
        compare(RIGHT, op, l, c)?;
        c.extend([Return, End]);
    }
    is(BETWEEN, c);
    field(class, 3, 0, c);
    evaluate(HIGH, l, c)?;
    compare(RIGHT, GE, l, c)?;
    compare(HIGH, LE, l, c)?;
    c.extend([I32And, Return, End]);
    test(LEFT, S, l, c);
    c.extend([I32Eqz, If(E), I32Const(0), Return, End]);
    require(RIGHT, S, l, c);
    for (op, method, desc) in [
        (START, "startsWith", "(Ljava/lang/String;)Z"),
        (END, "endsWith", "(Ljava/lang/String;)Z"),
        (ANY, "contains", "(Ljava/lang/CharSequence;)Z"),
    ] {
        is(op, c);
        c.extend([
            LocalGet(LEFT),
            LocalGet(RIGHT),
            Call(call(S, method, desc, l)?),
            Return,
            End,
        ]);
    }
    let mut locals = vec![
        ValType::I32,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        ValType::I32,
        PAYLOAD,
    ];
    glob(l, c)?;
    locals.extend([ValType::I32; 11]);
    Ok(locals)
}

// Backtrack to the most recent '*' without recursive substring allocations.
// All positions are UTF-16 code-unit indices, just like String.charAt.
fn glob<R: Read + Seek>(l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    const I: u32 = 8;
    const J: u32 = 9;
    const A: u32 = 10;
    const B: u32 = 11;
    const STAR: u32 = 12;
    const SAVED: u32 = 13;
    const VALUE: u32 = 14;
    const TOKEN: u32 = 15;
    const HIT: u32 = 16;
    const NEG: u32 = 17;
    const LOW: u32 = 18;
    let len = call(S, "length", "()I", l)?;
    let at = call(S, "charAt", "(I)C", l)?;
    let inc = |i| [LocalGet(i), I32Const(1), I32Add, LocalSet(i)];
    let take = || [LocalGet(RIGHT), LocalGet(J), Call(at)];
    let token = |ch: char| [LocalGet(TOKEN), I32Const(ch as i32), I32Eq, If(E)];
    c.extend([
        LocalGet(LEFT),
        Call(len),
        LocalSet(A),
        LocalGet(RIGHT),
        Call(len),
        LocalSet(B),
        Loop(E),
        I32Const(0),
        LocalSet(HIT),
        LocalGet(J),
        LocalGet(B),
        I32LtU,
        If(E),
    ]);
    c.extend(take());
    c.push(LocalSet(TOKEN));
    c.extend(inc(J));
    c.extend(token('*'));
    c.extend([
        LocalGet(J),
        LocalSet(STAR),
        LocalGet(I),
        LocalSet(SAVED),
        Br(2),
        End,
        LocalGet(I),
        LocalGet(A),
        I32GeU,
        If(E),
        I32Const(0),
        Return,
        End,
        LocalGet(LEFT),
        LocalGet(I),
        Call(at),
        LocalSet(VALUE),
    ]);
    c.extend(token('?'));
    c.extend([I32Const(1), LocalSet(HIT), Else]);
    c.extend(token('['));
    c.extend([
        LocalGet(J),
        LocalGet(B),
        I32GeU,
        If(E),
        I32Const(0),
        Return,
        End,
    ]);
    c.extend(take());
    c.extend([I32Const(33), I32Eq, LocalTee(NEG), If(E)]);
    c.extend(inc(J));
    c.extend([
        End,
        Block(E),
        Loop(E),
        LocalGet(J),
        LocalGet(B),
        I32GeU,
        If(E),
        I32Const(0),
        Return,
        End,
    ]);
    c.extend(take());
    c.push(LocalSet(LOW));
    c.extend(inc(J));
    c.extend([
        LocalGet(LOW),
        I32Const(93),
        I32Eq,
        BrIf(1),
        LocalGet(J),
        I32Const(1),
        I32Add,
        LocalGet(B),
        I32LtU,
        If(E),
    ]);
    c.extend(take());
    c.extend([
        I32Const(45),
        I32Eq,
        LocalGet(RIGHT),
        LocalGet(J),
        I32Const(1),
        I32Add,
        Call(at),
        I32Const(93),
        I32Ne,
        I32And,
        If(E),
    ]);
    c.extend(inc(J));
    c.extend([LocalGet(VALUE), LocalGet(LOW), I32GeU, LocalGet(VALUE)]);
    c.extend(take());
    c.extend([I32LeU, I32And, LocalGet(HIT), I32Or, LocalSet(HIT)]);
    c.extend(inc(J));
    c.extend([
        Br(2),
        End,
        End,
        LocalGet(VALUE),
        LocalGet(LOW),
        I32Eq,
        LocalGet(HIT),
        I32Or,
        LocalSet(HIT),
        Br(0),
        End,
        End,
        LocalGet(HIT),
        LocalGet(NEG),
        I32Xor,
        LocalSet(HIT),
        Else,
    ]);
    c.extend(token('\\'));
    c.extend([
        LocalGet(J),
        LocalGet(B),
        I32GeU,
        If(E),
        I32Const(0),
        Return,
        End,
    ]);
    c.extend(take());
    c.push(LocalSet(TOKEN));
    c.extend(inc(J));
    c.extend([
        End,
        LocalGet(TOKEN),
        LocalGet(VALUE),
        I32Eq,
        LocalSet(HIT),
        End,
        End,
        Else,
        LocalGet(I),
        LocalGet(A),
        I32Eq,
        If(E),
        I32Const(1),
        Return,
        End,
        End,
        LocalGet(HIT),
        If(E),
    ]);
    c.extend(inc(I));
    c.extend([
        Else,
        LocalGet(STAR),
        I32Eqz,
        LocalGet(SAVED),
        LocalGet(A),
        I32GeU,
        I32Or,
        If(E),
        I32Const(0),
        Return,
        End,
    ]);
    c.extend(inc(SAVED));
    c.extend([
        LocalGet(SAVED),
        LocalSet(I),
        LocalGet(STAR),
        LocalSet(J),
        End,
        Br(0),
        End,
        Unreachable,
    ]);
    Ok(())
}
