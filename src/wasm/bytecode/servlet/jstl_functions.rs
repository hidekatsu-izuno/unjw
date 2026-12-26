//! Shared JSTL operations for values whose type is unknown at page translation.
use super::{Class, el::coercion};
use crate::wasm::bytecode::{
    collections::{self, Class as C},
    concat::word,
    documents::virtual_call,
    exceptions::{self, Builtin, PAYLOAD},
    instant::static_call,
    link::Linker,
};
use anyhow::Result;
use std::io::{Read, Seek};
use wasm_encoder::{BlockType, Instruction as W, ValType};

const STR: Builtin = Builtin::String;
const ARRAY: Builtin = Builtin::ReflectArray;

pub(super) fn emit<R: Read + Seek>(
    class: u32,
    join: bool,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    c.extend([
        W::LocalGet(0),
        W::RefIsNull,
        W::If(BlockType::Empty),
        if join {
            W::Call(word("", l))
        } else {
            W::I32Const(0)
        },
        W::Return,
        W::End,
    ]);
    if join {
        return join_array(class, l, c);
    }

    // Size is observable on user implementations. Iterators and enumerations
    // must be consumed exactly once and remain exhausted on return.
    for (owner, method) in [
        (STR, "length"),
        (Builtin::Collections(C::Collection), "size"),
        (Builtin::Collections(C::Map), "size"),
    ] {
        let ty = l.classes.load_builtin(owner);
        c.push(W::LocalGet(0));
        l.type_test(ty, c);
        c.extend([
            W::If(BlockType::Empty),
            W::LocalGet(0),
            W::Call(virtual_call(owner, method, "()I", l)?),
            W::Return,
            W::End,
        ]);
    }
    const COUNT: u32 = 2;
    for (kind, more, next) in [
        (C::Iterator, "hasNext", "next"),
        (C::Enumeration, "hasMoreElements", "nextElement"),
    ] {
        let owner = Builtin::Collections(kind);
        let ty = l.classes.load_builtin(owner);
        c.push(W::LocalGet(0));
        l.type_test(ty, c);
        c.extend([
            W::If(BlockType::Empty),
            W::Loop(BlockType::Empty),
            W::LocalGet(0),
            W::Call(virtual_call(owner, more, "()Z", l)?),
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::LocalGet(COUNT),
            W::Return,
            W::End,
            W::LocalGet(0),
            W::Call(virtual_call(owner, next, "()Ljava/lang/Object;", l)?),
            W::Drop,
            W::LocalGet(COUNT),
            W::I32Const(1),
            W::I32Add,
            W::LocalSet(COUNT),
            W::Br(0),
            W::End,
            W::End,
        ]);
    }
    array_length(class, false, l, c)?;
    Ok(vec![ValType::I32])
}

fn array_length<R: Read + Seek>(
    class: u32,
    join: bool,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    c.extend([
        W::LocalGet(0),
        W::Call(virtual_call(
            Builtin::Object,
            "getClass",
            "()Ljava/lang/Class;",
            l,
        )?),
        W::Call(virtual_call(Builtin::Class, "isArray", "()Z", l)?),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    coercion::function_error(
        join.then_some("class [Ljava.lang.String;"),
        if join { 2 } else { 1 },
        l,
        c,
    )?;
    c.extend([
        W::Throw(exceptions::TAG),
        W::End,
        W::LocalGet(0),
        W::Call(static_call(
            class,
            ARRAY,
            "getLength",
            "(Ljava/lang/Object;)I",
            l,
        )?),
    ]);
    Ok(())
}

fn join_array<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const LENGTH: u32 = 3;
    const INDEX: u32 = 4;
    const OUTPUT: u32 = 5;
    let strings = l.classes.load("[Ljava/lang/String;")?;
    c.push(W::LocalGet(0));
    l.type_test(strings, c);
    c.extend([
        W::If(BlockType::Empty),
        W::LocalGet(1),
        W::LocalGet(0),
        W::Call(static_call(
            class,
            STR,
            "join",
            "(Ljava/lang/CharSequence;[Ljava/lang/CharSequence;)Ljava/lang/String;",
            l,
        )?),
        W::Return,
        W::End,
        // EL treats the empty string as a null array.
        W::Call(word("", l)),
        W::LocalGet(0),
        W::Call(virtual_call(STR, "equals", "(Ljava/lang/Object;)Z", l)?),
        W::If(BlockType::Empty),
        W::Call(word("", l)),
        W::Return,
        W::End,
    ]);
    array_length(class, true, l, c)?;
    let builder = Builtin::StringBuilder;
    let (ty, init) = collections::constructor(class, builder, "()V", l)?;
    let append = virtual_call(
        builder,
        "append",
        "(Ljava/lang/String;)Ljava/lang/StringBuilder;",
        l,
    )?;
    // Coerce each array element on demand, avoiding an intermediate String[].
    c.extend([
        W::LocalSet(LENGTH),
        W::StructNewDefault(ty),
        W::LocalTee(OUTPUT),
        W::Call(init),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(INDEX),
        W::LocalGet(LENGTH),
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(INDEX),
        W::If(BlockType::Empty),
        W::LocalGet(OUTPUT),
        W::LocalGet(1),
        W::Call(append),
        W::Drop,
        W::End,
        W::LocalGet(OUTPUT),
        W::LocalGet(0),
        W::LocalGet(INDEX),
        W::Call(static_call(
            class,
            ARRAY,
            "get",
            "(Ljava/lang/Object;I)Ljava/lang/Object;",
            l,
        )?),
        W::Call(static_call(
            class,
            Builtin::Servlet(Class::ElIndex),
            "stringArgument",
            "(Ljava/lang/Object;)Ljava/lang/String;",
            l,
        )?),
        W::Call(append),
        W::Drop,
        W::LocalGet(INDEX),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(INDEX),
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(OUTPUT),
        W::Call(virtual_call(
            builder,
            "toString",
            "()Ljava/lang/String;",
            l,
        )?),
    ]);
    Ok(vec![ValType::I32, ValType::I32, PAYLOAD])
}
