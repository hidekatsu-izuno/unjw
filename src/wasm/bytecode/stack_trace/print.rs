//! Throwable rendering over the same WasmGC references used by Java code.

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, Instruction as W, ValType};

use crate::java::classfile::MethodRef;

use super::{
    super::{
        Body, Signature, Value, concat,
        exceptions::{self, Builtin, PAYLOAD, SUPPRESSED_FIELD, TRACE_FIELD},
        link::{Linker, NULL_REF},
        monitor, print_stream, writers,
    },
    cast, get, set,
};

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
pub(in crate::wasm::bytecode) enum Sink {
    Stream,
    Writer,
}

const STRING: &str = "()Ljava/lang/String;";
const PRINT_OBJECT: &str = "(Ljava/lang/Object;)V";
const PRINT_STREAM: &str = "(Ljava/io/PrintStream;)V";
const PRINT_WRITER: &str = "(Ljava/io/PrintWriter;)V";

impl Sink {
    pub fn print_descriptor(self) -> &'static str {
        match self {
            Self::Stream => PRINT_STREAM,
            Self::Writer => PRINT_WRITER,
        }
    }

    fn class(self) -> Builtin {
        match self {
            Self::Stream => Builtin::PrintStream,
            Self::Writer => Builtin::Writer(writers::Class::PrintWriter),
        }
    }
}

pub(in crate::wasm::bytecode) fn default_print<R: Read + Seek>(
    throwable: u32,
    linker: &mut Linker<R>,
    mut code: Vec<W<'static>>,
) -> Result<Body> {
    let (initialize, stream) = linker.standard_error();
    let print = virtual_method(
        throwable,
        Builtin::Throwable,
        "printStackTrace",
        PRINT_STREAM,
        linker,
    )?;
    code.extend([
        W::Call(initialize),
        W::LocalGet(0),
        W::GlobalGet(stream),
        W::Call(print),
        W::End,
    ]);
    Ok(Body::new([], code))
}

pub(in crate::wasm::bytecode) fn uncaught_thread<R: Read + Seek>(
    exception: u32,
    thread: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let (initialize, stream) = linker.standard_error();
    let throwable = linker.classes.load_builtin(Builtin::Throwable);
    let print = virtual_method(
        throwable,
        Builtin::PrintStream,
        "print",
        "(Ljava/lang/String;)V",
        linker,
    )?;
    let trace = virtual_method(
        throwable,
        Builtin::Throwable,
        "printStackTrace",
        PRINT_STREAM,
        linker,
    )?;
    code.extend([W::Call(initialize), W::GlobalGet(stream)]);
    code.extend([
        W::Call(concat::word("Exception in thread \"", linker)),
        W::LocalGet(thread),
        W::Call(concat::word("\" ", linker)),
        W::Call(linker.concatenate_strings(3)),
    ]);
    code.extend([
        W::Call(print),
        W::LocalGet(exception),
        W::GlobalGet(stream),
        W::Call(trace),
    ]);
    Ok(())
}

pub(in crate::wasm::bytecode) fn print_to<R: Read + Seek>(
    sink: Sink,
    linker: &mut Linker<R>,
    mut code: Vec<W<'static>>,
) -> Result<Body> {
    linker.enable_stack_traces()?;
    let visit = linker.builtin_instance(Builtin::TracePrintVisit);
    let empty = concat::word("", linker);
    let null = linker.exception(Builtin::NullPointerException);
    code.extend([W::LocalGet(SINK), W::RefIsNull, W::If(BlockType::Empty)]);
    code.extend(exceptions::throw_new(null));
    // Hold the destination monitor across the entire traversal, including
    // user overrides of println, toString and getCause.
    const LOCK: u32 = 2;
    const ERROR: u32 = 3;
    let exit = linker.monitor(monitor::Operation::Exit);
    code.push(W::End);
    if linker.classes.target_release() == 21 {
        let class = linker.builtin_instance(sink.class());
        match sink {
            Sink::Writer => code.extend(get(class, writers::LOCK, SINK)),
            Sink::Stream => code.extend(get(class, print_stream::PRINT_LOCK, SINK)),
        }
    } else {
        code.push(W::LocalGet(SINK));
    }
    code.extend([
        W::LocalTee(LOCK),
        W::Call(linker.monitor(monitor::Operation::Enter)),
    ]);
    exceptions::open_catch(&mut code);
    code.extend([
        W::LocalGet(THROWN),
        W::LocalGet(SINK),
        W::RefNull(NULL_REF),
        W::Call(empty),
        W::Call(empty),
        W::StructNewDefault(visit),
        W::I32Const(1),
        W::Call(linker.stack_print(sink)),
        W::LocalGet(LOCK),
        W::Call(exit),
        W::Return,
    ]);
    exceptions::close_catch(&mut code);
    code.extend([
        W::LocalSet(ERROR),
        W::LocalGet(LOCK),
        W::Call(exit),
        W::LocalGet(ERROR),
        W::Throw(exceptions::TAG),
        W::End,
    ]);
    Ok(Body::new([PAYLOAD; 2], code))
}

const THROWN: u32 = 0;
const SINK: u32 = 1;
const ENCLOSING: u32 = 2;
const PREFIX: u32 = 3;
const CAPTION: u32 = 4;
const VISITED: u32 = 5;
const ROOT: u32 = 6;
const CURSOR: u32 = 7;
const TRACE: u32 = 8;
const SUPPRESSED: u32 = 9;
const CHILD_PREFIX: u32 = 10;
const CAUSE: u32 = 11;
const TOTAL: u32 = 12;
const VISIBLE: u32 = 13;
const PARENT_COUNT: u32 = 14;
const INDEX: u32 = 15;
const SUPPRESSED_COUNT: u32 = 16;
const VISIT_OBJECT: u32 = 0;
const VISIT_NEXT: u32 = 1;

pub(in crate::wasm::bytecode) fn emit<R: Read + Seek>(
    sink: Sink,
    linker: &mut Linker<R>,
) -> Result<(Signature, Body)> {
    let throwable = linker.classes.load_builtin(Builtin::Throwable);
    let output = linker.classes.load_builtin(sink.class());
    let visit = linker.classes.load_builtin(Builtin::TracePrintVisit);
    let array = linker.enable_stack_traces()?.array;
    linker.classes.load("[Ljava/lang/Throwable;")?;
    let suppressed_array = linker.classes.reference_array().unwrap();
    let string = linker.runtime_string();
    let chars = linker.classes.load("[C")?;

    let print = virtual_method(throwable, sink.class(), "println", PRINT_OBJECT, linker)?;
    let description = virtual_method(throwable, Builtin::Throwable, "toString", STRING, linker)?;
    let element_text = virtual_method(
        throwable,
        Builtin::StackTraceElement,
        "toString",
        STRING,
        linker,
    )?;
    let element_equals = virtual_method(
        throwable,
        Builtin::StackTraceElement,
        "equals",
        "(Ljava/lang/Object;)Z",
        linker,
    )?;
    let cause = virtual_method(
        throwable,
        Builtin::Throwable,
        "getCause",
        "()Ljava/lang/Throwable;",
        linker,
    )?;
    let traverse = linker.stack_print(sink);

    let mut code = Vec::new();
    // Use reference equality even if a Throwable overrides equals().
    code.extend(get(visit, VISIT_NEXT, VISITED));
    code.extend([
        W::LocalSet(CURSOR),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(CURSOR),
        W::RefIsNull,
        W::BrIf(1),
    ]);
    code.extend(get(visit, VISIT_OBJECT, CURSOR));
    code.extend([
        W::LocalGet(THROWN),
        W::RefEq,
        W::If(BlockType::Empty),
        W::LocalGet(SINK),
        W::LocalGet(PREFIX),
        W::LocalGet(CAPTION),
        W::Call(concat::word("[CIRCULAR REFERENCE: ", linker)),
        W::LocalGet(THROWN),
        W::Call(description),
        W::Call(concat::word("]", linker)),
        W::Call(linker.concatenate_strings(5)),
        W::Call(print),
        W::Return,
        W::End,
    ]);
    code.extend(get(visit, VISIT_NEXT, CURSOR));
    code.extend([W::LocalSet(CURSOR), W::Br(0), W::End, W::End]);
    code.extend([W::LocalGet(VISITED), cast(visit), W::LocalGet(THROWN)]);
    code.extend(get(visit, VISIT_NEXT, VISITED));
    code.extend([W::StructNew(visit), set(visit, VISIT_NEXT)]);

    // The root reads its trace after printing its description. Enclosed
    // exceptions snapshot their trace before printing so shared frames can be counted.
    code.extend([
        W::LocalGet(ROOT),
        W::If(BlockType::Empty),
        W::LocalGet(SINK),
        W::LocalGet(THROWN),
        W::Call(print),
        W::End,
    ]);
    code.extend(get(throwable, TRACE_FIELD, THROWN));
    code.push(W::LocalSet(TRACE));
    length(array, TRACE, &mut code);
    code.extend([W::LocalTee(TOTAL), W::LocalSet(VISIBLE)]);
    length(array, ENCLOSING, &mut code);
    code.extend([
        W::LocalSet(PARENT_COUNT),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
    ]);
    code.extend([
        W::LocalGet(VISIBLE),
        W::I32Eqz,
        W::LocalGet(PARENT_COUNT),
        W::I32Eqz,
        W::I32Or,
        W::BrIf(1),
    ]);
    for (trace, count) in [(TRACE, VISIBLE), (ENCLOSING, PARENT_COUNT)] {
        code.extend([
            W::LocalGet(trace),
            cast(array),
            W::LocalGet(count),
            W::I32Const(1),
            W::I32Sub,
            W::ArrayGet(array),
        ]);
    }
    code.extend([W::Call(element_equals), W::I32Eqz, W::BrIf(1)]);
    for count in [VISIBLE, PARENT_COUNT] {
        code.extend([
            W::LocalGet(count),
            W::I32Const(1),
            W::I32Sub,
            W::LocalSet(count),
        ]);
    }
    code.extend([W::Br(0), W::End, W::End]);
    code.extend([
        W::LocalGet(ROOT),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(SINK),
        W::LocalGet(PREFIX),
        W::LocalGet(CAPTION),
        W::LocalGet(THROWN),
        W::Call(description),
        W::Call(linker.concatenate_strings(3)),
        W::Call(print),
        W::End,
    ]);

    code.extend([
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(INDEX),
        W::LocalGet(VISIBLE),
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(SINK),
        W::LocalGet(PREFIX),
        W::Call(concat::word("\tat ", linker)),
    ]);
    array_entry(array, TRACE, INDEX, &mut code);
    code.extend([
        W::Call(element_text),
        W::Call(linker.concatenate_strings(3)),
        W::Call(print),
    ]);
    next(&mut code);
    code.extend([
        W::LocalGet(TOTAL),
        W::LocalGet(VISIBLE),
        W::I32Ne,
        W::If(BlockType::Empty),
        W::LocalGet(SINK),
        W::LocalGet(PREFIX),
        W::Call(concat::word("\t... ", linker)),
        W::LocalGet(TOTAL),
        W::LocalGet(VISIBLE),
        W::I32Sub,
        W::I64ExtendI32U,
        W::Call(linker.integral_chars()),
        cast(chars),
        W::StructNew(string),
        W::Call(concat::word(" more", linker)),
        W::Call(linker.concatenate_strings(4)),
        W::Call(print),
        W::End,
    ]);

    // Mutating the suppressed list replaces its backing array. Retain the
    // original array for the duration of this iteration.
    code.extend(get(throwable, SUPPRESSED_FIELD, THROWN));
    code.push(W::LocalSet(SUPPRESSED));
    length(suppressed_array, SUPPRESSED, &mut code);
    code.extend([W::LocalTee(SUPPRESSED_COUNT), W::If(BlockType::Empty)]);
    code.extend([
        W::LocalGet(PREFIX),
        W::Call(concat::word("\t", linker)),
        W::Call(linker.concatenate_strings(2)),
        W::LocalSet(CHILD_PREFIX),
        W::I32Const(0),
        W::LocalSet(INDEX),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(INDEX),
        W::LocalGet(SUPPRESSED_COUNT),
        W::I32GeU,
        W::BrIf(1),
    ]);
    array_entry(suppressed_array, SUPPRESSED, INDEX, &mut code);
    child(CHILD_PREFIX, "Suppressed: ", traverse, linker, &mut code);
    next(&mut code);
    code.extend([
        W::End,
        W::LocalGet(THROWN),
        W::Call(cause),
        W::LocalTee(CAUSE),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(CAUSE),
    ]);
    child(PREFIX, "Caused by: ", traverse, linker, &mut code);
    code.extend([W::End, W::End]);

    let signature = Signature {
        params: vec![
            Value::Ref(throwable),
            Value::Ref(output),
            Value::Ref(array),
            Value::Ref(string),
            Value::Ref(string),
            Value::Ref(visit),
            Value::Int,
        ],
        result: None,
    };
    let locals = [PAYLOAD; 5].into_iter().chain([ValType::I32; 5]);
    Ok((signature, Body::new(locals, code)))
}

fn length(array: u32, local: u32, code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalGet(local),
        W::RefIsNull,
        W::If(BlockType::Result(ValType::I32)),
        W::I32Const(0),
        W::Else,
        W::LocalGet(local),
        cast(array),
        W::ArrayLen,
        W::End,
    ]);
}

fn array_entry(array: u32, local: u32, index: u32, code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalGet(local),
        cast(array),
        W::LocalGet(index),
        W::ArrayGet(array),
    ]);
}

fn next(code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalGet(INDEX),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(INDEX),
        W::Br(0),
        W::End,
        W::End,
    ]);
}

fn child<R: Read + Seek>(
    prefix: u32,
    caption: &str,
    traverse: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.extend([
        W::LocalGet(SINK),
        W::LocalGet(TRACE),
        W::LocalGet(prefix),
        W::Call(concat::word(caption, linker)),
        W::LocalGet(VISITED),
        W::I32Const(0),
        W::Call(traverse),
    ]);
}

fn virtual_method<R: Read + Seek>(
    caller: u32,
    class: Builtin,
    name: &str,
    descriptor: &str,
    linker: &mut Linker<R>,
) -> Result<u32> {
    let reference = MethodRef {
        class: class.name().into(),
        name: name.into(),
        descriptor: descriptor.into(),
    };
    Ok(linker.virtual_call(caller, &reference, false)?.0)
}
