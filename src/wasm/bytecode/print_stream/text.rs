use super::*;
use crate::wasm::{
    archive_runtime::{self as abi, text_writer},
    bytecode::{arrays::ARRAY_HEAP, standard},
};

pub(super) fn print<R: Read + Seek>(
    class: u32,
    value: Value,
    line: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let input = if matches!(value, Value::Empty) { 1 } else { 2 };
    let chars = linker.classes.load("[C")?;
    let string = linker.runtime_string();
    console_primitive(class, value, line, linker, code);
    if line && !matches!(value, Value::Empty) {
        split_line(class, value, linker, code)?;
    }
    match value {
        Value::Empty => {
            let empty = linker.string_literal(&[]).1;
            code.push(W::Call(empty));
            code.extend(standard::backing(string, chars));
        }
        Value::Chars => {
            documents::nonnull(1, linker, code);
            code.extend([W::LocalGet(1), cast(chars)]);
        }
        Value::Text(argument) => concat::argument_chars(argument, 1, string, chars, linker, code)?,
    }
    code.push(W::LocalSet(input));

    exceptions::open_catch(code);
    ensure_open(class, linker, code);
    get(class, CONSOLE, code);
    code.push(W::If(BlockType::Empty));
    get(class, CONSOLE, code);
    code.extend([
        W::LocalGet(input),
        W::RefCastNonNull(ARRAY_HEAP),
        W::I32Const(if line { abi::TEXT_LINE } else { abi::TEXT }),
        W::Call(linker.import(Import::PrintText)),
        W::Return,
        W::End,
    ]);
    let mode = if line && linker.classes.target_release() == 8 {
        // For non-console streams split_line already printed the argument.
        // Only the no-argument println reaches this point.
        get(class, LEGACY_SEPARATOR, code);
        code.push(W::LocalSet(input));
        documents::nonnull(input, linker, code);
        code.push(W::LocalGet(input));
        code.extend(standard::backing(string, chars));
        code.push(W::LocalSet(input));
        text_writer::PRINT
    } else if line {
        text_writer::PRINTLN
    } else {
        text_writer::PRINT
    };
    let mut locals = vec![PAYLOAD];
    let single = !line && matches!(value, Value::Text(concat::Argument::Primitive(Primitive::Char)));
    locals.extend(encode(class, input + 1, Some(input), mode, single, linker, code)?);
    get(class, AUTO, code);
    code.push(W::If(BlockType::Empty));
    if line {
        bytes::flush_target(class, linker, code)?;
    } else if !single {
        // An encoded byte array already triggers auto-flush. The text API
        // also flushes when its input contained a newline character.
        let index = input + locals.len() as u32;
        locals.push(I32);
        code.push(W::Loop(BlockType::Empty));
        code.extend([
            W::LocalGet(index),
            W::LocalGet(input),
            cast(chars),
            W::ArrayLen,
            W::I32LtU,
            W::If(BlockType::Empty),
            W::LocalGet(input),
            cast(chars),
            W::LocalGet(index),
            W::ArrayGetU(chars),
            W::I32Const(10),
            W::I32Eq,
            W::If(BlockType::Empty),
        ]);
        bytes::flush_target(class, linker, code)?;
        code.extend([
            W::Else,
            W::LocalGet(index),
            W::I32Const(1),
            W::I32Add,
            W::LocalSet(index),
            W::Br(2),
            W::End,
            W::End,
            W::End,
        ]);
    }
    code.extend([W::End, W::Return]);
    exceptions::close_catch(code);
    record_error(class, input + locals.len() as u32, true, linker, code)?;
    locals.push(PAYLOAD);
    Ok(locals)
}

fn console_primitive<R: Read + Seek>(
    class: u32,
    value: Value,
    line: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let kind = match value {
        Value::Text(concat::Argument::Primitive(Primitive::Boolean)) => abi::BOOLEAN,
        Value::Text(concat::Argument::Primitive(Primitive::Char)) => abi::CHARACTER,
        Value::Text(concat::Argument::Primitive(Primitive::Int | Primitive::Long)) => abi::INTEGER,
        _ => return,
    };
    get(class, CONSOLE, code);
    code.extend([W::I32Eqz, W::I32Eqz]);
    get(class, CLOSING, code);
    code.extend([W::I32Eqz, W::I32And, W::If(BlockType::Empty)]);
    get(class, CONSOLE, code);
    code.push(W::LocalGet(1));
    let output = if matches!(
        value,
        Value::Text(concat::Argument::Primitive(Primitive::Long))
    ) {
        Import::PrintLong
    } else {
        code.push(W::I32Const(kind));
        Import::PrintInt
    };
    code.extend([
        W::I32Const(i32::from(line)),
        W::Call(linker.import(output)),
        W::Return,
        W::End,
    ]);
}

fn split_line<R: Read + Seek>(
    class: u32,
    value: Value,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    get(class, CONSOLE, code);
    code.extend([W::I32Eqz, W::If(BlockType::Empty)]);
    let combined_lines = linker.classes.target_release() >= 17;
    if combined_lines {
        code.extend([
            W::LocalGet(0),
            W::Call(linker.object_class_function()),
            W::Call(linker.class_mirror(class).1),
            W::RefEq,
            W::I32Eqz,
            W::If(BlockType::Empty),
        ]);
    }
    // Older PrintStreams and subclasses invoke print before emitting the newline.
    code.push(W::LocalGet(0));
    let descriptor = match value {
        Value::Text(concat::Argument::Object) => {
            unreachable!("objects are converted before locking")
        }
        Value::Text(concat::Argument::String) => {
            code.push(W::LocalGet(1));
            "(Ljava/lang/String;)V".to_owned()
        }
        Value::Text(concat::Argument::Primitive(primitive)) => {
            code.push(W::LocalGet(1));
            format!("({})V", primitive.descriptor())
        }
        Value::Chars => {
            code.push(W::LocalGet(1));
            "([C)V".to_owned()
        }
        Value::Empty => unreachable!("an empty line needs no print call"),
    };
    let print = call(Builtin::PrintStream, "print", &descriptor, linker)?;
    let newline = call(Builtin::PrintStream, "println", "()V", linker)?;
    code.extend([
        W::Call(print),
        W::LocalGet(0),
        W::Call(newline),
        W::Return,
        W::End,
    ]);
    if combined_lines {
        code.push(W::End);
    }
    Ok(())
}

pub(super) fn encode<R: Read + Seek>(
    class: u32,
    local: u32,
    input: Option<u32>,
    mode: i32,
    single: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    get(class, ENCODER, code);
    code.push(W::RefAsNonNull);
    if let Some(input) = input {
        code.extend([
            W::LocalGet(input),
            W::RefCastNonNull(ARRAY_HEAP),
            W::I32Const(0),
            W::LocalGet(input),
            W::RefCastNonNull(ARRAY_HEAP),
            W::ArrayLen,
        ]);
    } else {
        code.extend([W::RefNull(ARRAY_HEAP), W::I32Const(0), W::I32Const(0)]);
    }
    let bytes = linker.classes.load("[B")?;
    let batch = linker.classes.load("[[B")?;
    code.extend([
        W::I32Const(mode),
        W::I32Const(0),
        W::ArrayNewDefault(bytes),
        W::I32Const(0),
        W::ArrayNewDefault(batch),
        W::Call(linker.import(Import::StreamWriterEncode)),
        W::LocalSet(local),
    ]);
    let (index, chunk) = (local + 1, local + 2);

    code.extend([
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(index),
        W::LocalGet(local),
        cast(batch),
        W::ArrayLen,
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(local),
        cast(batch),
        W::LocalGet(index),
        W::ArrayGet(batch),
        W::LocalSet(chunk),
    ]);
    let mut locals = vec![PAYLOAD, I32, PAYLOAD];
    if single {
        // print(char) dispatches each encoded byte to write(int), which
        // owns the newline flush. An array write would flush every char.
        let offset = local + 3;
        locals.push(I32);
        code.extend([
            W::I32Const(0),
            W::LocalSet(offset),
            W::Block(BlockType::Empty),
            W::Loop(BlockType::Empty),
            W::LocalGet(offset),
            W::LocalGet(chunk),
            cast(bytes),
            W::ArrayLen,
            W::I32GeU,
            W::BrIf(1),
            W::LocalGet(0),
            W::LocalGet(chunk),
            cast(bytes),
            W::LocalGet(offset),
            W::ArrayGetU(bytes),
            W::Call(call(Builtin::PrintStream, "write", "(I)V", linker)?),
            W::LocalGet(offset),
            W::I32Const(1),
            W::I32Add,
            W::LocalSet(offset),
            W::Br(0),
            W::End,
            W::End,
        ]);
    } else {
        let write = call(Builtin::PrintStream, "write", RANGE, linker)?;
        code.extend([
            W::LocalGet(0),
            W::LocalGet(chunk),
            W::I32Const(0),
            W::LocalGet(chunk),
            cast(bytes),
            W::ArrayLen,
            W::Call(write),
        ]);
    }
    code.extend([
        W::LocalGet(index),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(index),
        W::Br(0),
        W::End,
        W::End,
    ]);
    Ok(locals)
}
