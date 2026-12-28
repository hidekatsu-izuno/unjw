use super::*;
use crate::wasm::bytecode::{arrays::ARRAY_HEAP, resource};

pub(super) fn write<R: Read + Seek>(
    class: u32,
    range: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let scratch = if range { 4 } else { 2 };
    exceptions::open_catch(code);
    ensure_open(class, linker, code);
    get(class, CONSOLE, code);
    code.push(W::If(BlockType::Empty));
    if range {
        resource::buffer_capacity(
            scratch,
            linker.exception(Builtin::NullPointerException),
            code,
        );
        resource::check_buffer(
            2,
            3,
            scratch,
            linker.exception(Builtin::IndexOutOfBoundsException),
            code,
        );
    }
    get(class, CONSOLE, code);
    if range {
        code.extend([
            W::LocalGet(1),
            W::RefCastNonNull(ARRAY_HEAP),
            W::LocalGet(2),
            W::LocalGet(3),
        ]);
    } else {
        code.extend([W::RefNull(ARRAY_HEAP), W::LocalGet(1), W::I32Const(0)]);
    }
    code.extend([
        W::Call(linker.import(Import::PrintBytes)),
        W::Return,
        W::End,
    ]);
    get(class, OUT, code);
    code.push(W::LocalGet(1));
    if range {
        code.extend([W::LocalGet(2), W::LocalGet(3)]);
    }
    code.push(W::Call(call(
        Builtin::OutputStream,
        "write",
        if range { RANGE } else { "(I)V" },
        linker,
    )?));
    get(class, AUTO, code);
    if !range {
        code.extend([W::LocalGet(1), W::I32Const(10), W::I32Eq, W::I32And]);
    }
    code.push(W::If(BlockType::Empty));
    flush_target(class, linker, code)?;
    code.extend([W::End, W::Return]);
    exceptions::close_catch(code);
    let error = scratch + u32::from(range);
    record_error(class, error, true, linker, code)?;
    Ok(if range {
        vec![I32, PAYLOAD]
    } else {
        vec![PAYLOAD]
    })
}

pub(super) fn flush<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    exceptions::open_catch(code);
    ensure_open(class, linker, code);
    get(class, CONSOLE, code);
    code.extend([W::I32Eqz, W::If(BlockType::Empty)]);
    flush_target(class, linker, code)?;
    code.extend([W::End, W::Return]);
    exceptions::close_catch(code);
    record_error(class, 1, false, linker, code)?;
    Ok(vec![PAYLOAD])
}

pub(super) fn flush_target<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    get(class, OUT, code);
    code.push(W::Call(call(
        Builtin::OutputStream,
        "flush",
        "()V",
        linker,
    )?));
    Ok(())
}

pub(super) fn close<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    get(class, CLOSING, code);
    code.extend([W::If(BlockType::Empty), W::Return, W::End]);
    put(class, CLOSING, W::I32Const(1), code);
    get(class, CONSOLE, code);
    code.push(W::If(BlockType::Empty));
    get(class, CONSOLE, code);
    code.extend([W::Call(linker.import(Import::SystemOutputClose)), W::Return, W::End]);

    code.push(W::Block(BlockType::Empty));
    exceptions::open_catch(code);
    let mut locals = text::encode(class, 1, None, 2, false, linker, code)?;
    if linker.classes.target_release() >= 17 {
        code.extend([
            W::LocalGet(0),
            W::Call(call(Builtin::PrintStream, "flush", "()V", linker)?),
        ]);
    }
    get(class, OUT, code);
    code.push(W::Call(call(
        Builtin::OutputStream,
        "close",
        "()V",
        linker,
    )?));
    code.push(W::Br(2));
    exceptions::close_catch(code);
    let error = 1 + locals.len() as u32;
    record_error(class, error, false, linker, code)?;
    code.push(W::End);
    put(class, OUT, W::RefNull(NULL_REF), code);
    put(
        class,
        ENCODER,
        W::RefNull(RefType::EXTERNREF.heap_type),
        code,
    );
    locals.push(PAYLOAD);
    Ok(locals)
}

pub(super) fn check_error<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    get(class, CONSOLE, code);
    code.push(W::If(BlockType::Empty));
    get(class, CONSOLE, code);
    code.push(W::Call(linker.import(Import::PrintError)));
    get(class, ERROR, code);
    code.extend([W::I32Or, W::Return, W::End]);
    get(class, OUT, code);
    code.extend([W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty)]);
    code.extend([
        W::LocalGet(0),
        W::Call(call(Builtin::PrintStream, "flush", "()V", linker)?),
        W::End,
    ]);
    get(class, OUT, code);
    code.extend([
        W::RefTestNonNull(HeapType::Concrete(class)),
        W::If(BlockType::Empty),
    ]);
    get(class, OUT, code);
    code.extend([
        W::Call(call(Builtin::PrintStream, "checkError", "()Z", linker)?),
        W::Return,
        W::End,
    ]);
    get(class, ERROR, code);
    Ok(Vec::new())
}
