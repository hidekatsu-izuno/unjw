use super::*;
use crate::java::classfile::swing::size::{FIELDS, SIZE};

pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    let mut fields = [0; 4];
    for (i, (key, ty)) in FIELDS.into_iter().enumerate() {
        fields[i] = slot(l, class, m, SIZE, key, ty)?;
    }
    match m.name.as_str() {
        "<init>" => {
            nonnull(0, l, &mut c);
            for (i, index) in fields.into_iter().enumerate() {
                c.extend([LocalGet(0), cast(class)]);
                if m.descriptor == "()V" {
                    c.push(if i == 3 {
                        F32Const(0.5f32.into())
                    } else {
                        I32Const(0)
                    });
                } else {
                    c.push(LocalGet(i as u32 + 1));
                    if i == 3 {
                        c.push(Call(l.import(Import::SwingAlignment)));
                    }
                }
                c.push(store(class, index));
            }
        }
        "toString" => {
            nonnull(0, l, &mut c);
            let builder = "java/lang/StringBuilder";
            let id = l.allocate(class, builder)?;
            let init = l
                .construct(class, &method(builder, "<init>", "()V"), id, id)?
                .context("size string")?;
            locals.push(PAYLOAD);
            c.extend([l.new_object(id), LocalTee(1), Call(init), LocalGet(1)]);
            let literal = l
                .virtual_call(
                    class,
                    &method(
                        builder,
                        "append",
                        "(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                    ),
                    false,
                )?
                .0;
            for (i, sep) in ["[", ",", ",", "]@"].into_iter().enumerate() {
                c.extend([
                    Call(l.string_literal(&sep.encode_utf16().collect::<Vec<_>>()).1),
                    Call(literal),
                ]);
                field(class, fields[i], 0, &mut c);
                let desc = format!("({})Ljava/lang/StringBuilder;", FIELDS[i].1);
                c.push(Call(
                    l.virtual_call(class, &method(builder, "append", &desc), false)?
                        .0,
                ));
            }
            c.push(Call(
                l.virtual_call(
                    class,
                    &method(builder, "toString", "()Ljava/lang/String;"),
                    false,
                )?
                .0,
            ));
        }
        "adjustSizes" => {
            let ints = l.classes.load("[I")?;
            c.extend([I32Const(0), l.new_array(ints)]);
        }
        _ => {
            let positions = m.name.starts_with("calculate");
            let aligned = m.name.contains("Aligned");
            let args = l.signature(&m.descriptor)?.params.len() as u32;
            let children = if positions { 2 } else { 0 };
            nonnull(children, l, &mut c);
            if positions && aligned {
                nonnull(1, l, &mut c);
            }
            let ints = l.classes.load("[I")?;
            l.classes.load("[Ljava/lang/Object;")?;
            let refs = l
                .classes
                .reference_array()
                .context("size requirements array")?;
            c.extend([
                I32Const(i32::from(aligned) + 2 * i32::from(positions)),
                if positions { LocalGet(0) } else { I32Const(0) },
            ]);
            if aligned && positions {
                field(class, fields[3], 1, &mut c);
            } else {
                c.push(F32Const(0f32.into()));
            }
            c.extend([
                if args == 6 { LocalGet(5) } else { I32Const(1) },
                LocalGet(children),
                cast(refs),
            ]);
            for arg in [3, 4] {
                if positions {
                    c.extend([LocalGet(arg), RefCastNullable(HeapType::Concrete(ints))]);
                } else {
                    c.push(RefNull(HeapType::Concrete(ints)));
                }
            }
            for index in fields {
                c.push(I32Const(index as i32));
            }
            c.push(Call(l.import(Import::SwingSize)));
            locals.extend([
                ValType::I32,
                ValType::I32,
                ValType::I32,
                ValType::F32,
                ValType::I32,
            ]);
            for i in (args..args + 5).rev() {
                c.push(LocalSet(i));
            }
            for (status, error) in [
                (1, Builtin::NullPointerException),
                (2, Builtin::ArrayIndexOutOfBoundsException),
            ] {
                c.extend([
                    LocalGet(args + 4),
                    I32Const(status),
                    I32Eq,
                    If(BlockType::Empty),
                ]);
                throw(error, l, &mut c);
                c.push(End);
            }
            if !positions {
                let id = l.allocate(class, SIZE)?;
                locals.push(PAYLOAD);
                c.extend([l.new_object(id), LocalSet(args + 5)]);
                for (i, index) in fields.into_iter().enumerate() {
                    c.extend([
                        LocalGet(args + 5),
                        cast(class),
                        LocalGet(args + i as u32),
                        store(class, index),
                    ]);
                }
                c.push(LocalGet(args + 5));
            }
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}

pub(super) fn sequence<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
) -> Result<Body> {
    use crate::java::classfile::swing::size::SEQUENCE;
    use unjw_swing::size_sequence::SequenceOp as Op;
    let slot = slot(l, class, m, SEQUENCE, "a", "[I")?;
    let ints = l.classes.load("[I")?;
    let mut code = vec![];
    nonnull(0, l, &mut code);
    let op = match m.name.as_str() {
        "<init>" if m.descriptor != "([I)V" => Op::Fill,
        "<init>" | "setSizes" => Op::Load,
        "getSizes" => Op::Sizes,
        "getPosition" => Op::Position,
        "getIndex" => Op::Index,
        "getSize" => Op::Size,
        "setSize" => Op::Set,
        "insertEntries" => Op::Insert,
        "removeEntries" => Op::Remove,
        _ => unreachable!(),
    };
    match op {
        Op::Fill => code.extend([I32Const(0), l.new_array(ints)]),
        Op::Load => {
            nonnull(1, l, &mut code);
            code.extend([LocalGet(1), cast(ints)])
        }
        _ => {
            field(class, slot, 0, &mut code);
            code.push(cast(ints))
        }
    }
    code.push(I32Const(op as i32));
    let args = l.signature(&m.descriptor)?.params.len() as u32;
    for i in 1..=3 {
        code.push(if i <= args && op != Op::Load {
            LocalGet(i)
        } else {
            I32Const(0)
        })
    }
    let seq = args + 1;
    let value = seq + 1;
    let status = seq + 2;
    code.extend([
        Call(l.import(Import::SwingSequence)),
        LocalSet(status),
        LocalSet(value),
        LocalSet(seq),
    ]);
    for (kind, error) in [
        (1, Builtin::NegativeArraySizeException),
        (2, Builtin::ArrayIndexOutOfBoundsException),
    ] {
        code.extend([
            LocalGet(status),
            I32Const(kind),
            I32Eq,
            If(BlockType::Empty),
        ]);
        throw(error, l, &mut code);
        code.push(End);
    }
    match op {
        Op::Position | Op::Index | Op::Size => code.push(LocalGet(value)),
        Op::Sizes => code.extend([LocalGet(seq), cast(ints)]),
        Op::Set => (),
        _ => code.extend([
            LocalGet(0),
            cast(class),
            LocalGet(seq),
            cast(ints),
            store(class, slot),
        ]),
    }
    code.push(End);
    Ok(Body::new(vec![PAYLOAD, ValType::I32, ValType::I32], code))
}
