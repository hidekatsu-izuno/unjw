use super::*;
use crate::java::classfile::MethodRef;

pub(super) const LOCATOR: u32 = exceptions::THROWABLE_FIELDS.len() as u32;

pub(super) fn location<R: Read + Seek>(
    class: u32,
    message: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let locator = Builtin::Document(SourceLocator);
    if message {
        field(class, exceptions::DETAIL_FIELD, 0, code);
        code.extend([
            W::LocalTee(1),
            W::RefIsNull,
            W::If(BlockType::Empty),
            literal("", linker),
            W::LocalSet(1),
            W::End,
        ]);
    } else {
        code.extend([literal("", linker), W::LocalSet(1)]);
    }
    field(class, LOCATOR, 0, code);
    code.extend([
        W::LocalTee(2),
        W::RefIsNull,
        W::If(BlockType::Empty),
        if message { W::LocalGet(1) } else { NONE },
        W::Return,
        W::End,
    ]);
    let concat = linker.concatenate_strings(3);
    code.extend([
        W::LocalGet(2),
        W::Call(virtual_call(locator, "getSystemId", GET_STRING, linker)?),
        W::LocalTee(3),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(1),
        literal("; SystemID: ", linker),
        W::LocalGet(3),
        W::Call(concat),
        W::LocalSet(1),
        W::End,
    ]);
    for (name, label) in [
        ("getLineNumber", "; Line#: "),
        ("getColumnNumber", "; Column#: "),
    ] {
        code.extend([
            W::LocalGet(2),
            W::Call(virtual_call(locator, name, "()I", linker)?),
            W::LocalTee(4),
            W::If(BlockType::Empty),
            W::LocalGet(1),
            literal(label, linker),
            W::LocalGet(4),
            W::I64ExtendI32S,
            W::Call(linker.integral_chars()),
            cast(linker.classes.load("[C")?),
            W::StructNew(linker.runtime_string()),
            W::Call(concat),
            W::LocalSet(1),
            W::End,
        ]);
    }
    code.push(W::LocalGet(1));
    Ok(vec![PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32])
}

pub(super) fn forward<R: Read + Seek>(
    class: u32,
    method: u8,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let (name, descriptor) = match method {
        0 => ("initCause", "(Ljava/lang/Throwable;)Ljava/lang/Throwable;"),
        1 => ("printStackTrace", "()V"),
        2 => ("printStackTrace", "(Ljava/io/PrintStream;)V"),
        3 => ("printStackTrace", "(Ljava/io/PrintWriter;)V"),
        _ => unreachable!(),
    };
    if method != 0 {
        field(class, LOCATOR, 0, code);
        code.extend([W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty)]);
        if method == 1 {
            let (init, err) = linker.standard_error();
            code.extend([W::Call(init), W::GlobalGet(err)]);
        } else {
            code.push(W::LocalGet(1));
        }
        let sink = if method == 3 {
            Builtin::by_name("java/io/PrintWriter").unwrap()
        } else {
            Builtin::PrintStream
        };
        code.extend([
            W::LocalGet(0),
            W::Call(virtual_call(TRANSFORM, "getLocationAsString", GET_STRING, linker)?),
            W::Call(virtual_call(sink, "println", "(Ljava/lang/String;)V", linker)?),
            W::End,
        ]);
    }
    let f = linker
        .special_call(
            class,
            &MethodRef {
                class: "java/lang/Throwable".into(),
                name: name.into(),
                descriptor: descriptor.into(),
            },
            false,
        )?
        .0;
    code.push(W::LocalGet(0));
    if method != 1 {
        code.push(W::LocalGet(1));
    }
    code.push(W::Call(f));
    Ok(())
}
