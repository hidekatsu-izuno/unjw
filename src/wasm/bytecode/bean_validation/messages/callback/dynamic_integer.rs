//! Small runtime-only subset for forwarded XML messages. Do not link an
//! EL context or invoke conversion methods on user-defined Number classes.
use super::*;

pub(super) fn emit<R: Read + Seek>(class: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let at = virtual_call(Builtin::String, "charAt", "(I)C", l)?;
    let length = virtual_call(Builtin::String, "length", "()I", l)?;
    let read = [W::LocalGet(TRIMMED), W::LocalGet(INDEX), W::Call(at)];
    let advance = [
        W::LocalGet(INDEX),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(INDEX),
    ];
    // Fall through to the original token on every parse failure.
    c.extend([
        W::Block(EMPTY),
        W::LocalGet(EL),
        W::I32Eqz,
        W::BrIf(0),
        W::LocalGet(TRIMMED),
        W::Call(concat::word("validatedValue", l)),
        W::Call(virtual_call(
            Builtin::String,
            "startsWith",
            "(Ljava/lang/String;)Z",
            l,
        )?),
        W::I32Eqz,
        W::BrIf(0),
    ]);
    for (i, ty) in [
        Primitive::Long,
        Primitive::Int,
        Primitive::Short,
        Primitive::Byte,
    ]
    .into_iter()
    .enumerate()
    {
        c.push(W::LocalGet(CURRENT));
        let wrapper = l.builtin_instance(Builtin::Wrapper(ty));
        l.type_test(wrapper, c);
        if i != 0 {
            c.push(W::I32Or);
        }
    }
    c.extend([
        W::I32Eqz,
        W::BrIf(0),
        W::LocalGet(TRIMMED),
        W::Call(length),
        W::LocalSet(LIMIT),
        W::I32Const("validatedValue".len() as i32),
        W::LocalSet(INDEX),
    ]);
    for operator in [true, false] {
        c.extend([
            W::Loop(EMPTY),
            W::LocalGet(INDEX),
            W::LocalGet(LIMIT),
            W::I32GeU,
            W::BrIf(1),
        ]);
        c.extend(read.clone());
        c.push(W::LocalSet(DIGIT));
        for (i, ch) in b" \t\r\n".iter().enumerate() {
            c.extend([W::LocalGet(DIGIT), W::I32Const(*ch as i32), W::I32Eq]);
            if i != 0 {
                c.push(W::I32Or);
            }
        }
        c.extend(advance.clone());
        c.extend([W::BrIf(0), W::End]);
        if operator {
            c.extend([W::LocalGet(DIGIT), W::LocalSet(OP)]);
            for (i, ch) in b"+-*".iter().enumerate() {
                c.extend([W::LocalGet(OP), W::I32Const(*ch as i32), W::I32Eq]);
                if i != 0 {
                    c.push(W::I32Or);
                }
            }
            c.extend([W::I32Eqz, W::BrIf(0)]);
        }
    }
    // DIGIT already holds the first non-whitespace character.
    c.extend([
        W::I64Const(0),
        W::LocalSet(RHS),
        W::Block(EMPTY),
        W::Loop(EMPTY),
        W::LocalGet(DIGIT),
        W::I32Const(48),
        W::I32Sub,
        W::LocalTee(DIGIT),
        W::I32Const(9),
        W::I32GtU,
        W::BrIf(2),
        W::LocalGet(RHS),
        W::I64Const(i64::MAX / 10),
        W::I64GtU,
        W::BrIf(2),
        W::LocalGet(RHS),
        W::I64Const(10),
        W::I64Mul,
        W::LocalGet(DIGIT),
        W::I64ExtendI32U,
        W::I64Add,
        W::LocalTee(RHS),
        W::I64Const(0),
        W::I64LtS,
        W::BrIf(2),
        W::LocalGet(INDEX),
        W::LocalGet(LIMIT),
        W::I32Eq,
        W::BrIf(1),
    ]);
    c.extend(read);
    c.push(W::LocalSet(DIGIT));
    c.extend(advance);
    c.extend([
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(CURRENT),
        W::Call(virtual_call(Builtin::Number, "longValue", "()J", l)?),
        W::LocalSet(LHS),
        W::LocalGet(OP),
        W::I32Const(43),
        W::I32Eq,
        W::If(BlockType::Result(ValType::I64)),
        W::LocalGet(LHS),
        W::LocalGet(RHS),
        W::I64Add,
        W::Else,
        W::LocalGet(OP),
        W::I32Const(45),
        W::I32Eq,
        W::If(BlockType::Result(ValType::I64)),
        W::LocalGet(LHS),
        W::LocalGet(RHS),
        W::I64Sub,
        W::Else,
        W::LocalGet(LHS),
        W::LocalGet(RHS),
        W::I64Mul,
        W::End,
        W::End,
        W::Call(static_call(
            class,
            Builtin::String,
            "valueOf",
            "(J)Ljava/lang/String;",
            l,
        )?),
        W::Br(1),
        W::End,
    ]);
    Ok(())
}
