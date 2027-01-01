//! Deferred JSTL loop variables keep their original EL expression. Indexed
//! values go through the caller's resolver on every access. Iterated values
//! retain a cursor and recreate it only for backward reads.
use super::{
    Class,
    Class::*,
    Op,
    emit::{cast, get, set},
};
use crate::{
    java::classfile::MethodRef,
    wasm::bytecode::{
        boxing::Primitive,
        collections::{self, Class as C},
        concat::word,
        documents::{nonnull, virtual_call},
        exceptions::{self, Builtin, PAYLOAD},
        instant::static_call,
        link::{Linker, NULL_REF},
    },
};
use anyhow::Result;
use std::io::{Read, Seek};
use wasm_encoder::{BlockType, Instruction as W, ValType};

const VALUE: Builtin = Builtin::Servlet(ElValueExpression);
const CONTEXT: Builtin = Builtin::Servlet(ElContext);
const GET: &str = "(Ljakarta/el/ELContext;)Ljava/lang/Object;";
const ITEM: &str = "(Ljakarta/el/ELContext;I)Ljava/lang/Object;";
const CURSOR: Builtin = Builtin::Collections(C::Iterator);

runtime_methods! {
    [pub(super) fn] class,name,descriptor => Op;
    (SqlExecutionTag,"addSQLParameter","(Ljava/lang/Object;)V") => Op::Abstract,
    (LoopTag,"getCurrent","()Ljava/lang/Object;") => Op::Abstract,
    (LoopTag,"getLoopStatus","()Ljakarta/servlet/jsp/jstl/core/LoopTagStatus;") => Op::Abstract,
    (IteratedExpression,"<init>","(Ljakarta/el/ValueExpression;Ljava/lang/String;)V") => Op::StoreFields{start:0,count:2},
    (IteratedExpression,"getValueExpression","()Ljakarta/el/ValueExpression;") => Op::Field(0),
    (IteratedExpression,"getItem",ITEM) => Op::JstlExpression,
    (IteratedValueExpression,"<init>","(Ljakarta/servlet/jsp/jstl/core/IteratedExpression;I)V") => Op::StoreFields{start:0,count:2},
    (IndexedValueExpression,"<init>","(Ljakarta/el/ValueExpression;I)V") => Op::JstlExpression,
    (IndexedValueExpression | IteratedValueExpression,"getValue",GET) => Op::JstlExpression,
    (IndexedValueExpression | IteratedValueExpression,"setValue","(Ljakarta/el/ELContext;Ljava/lang/Object;)V") => Op::JstlExpression,
    (IndexedValueExpression | IteratedValueExpression,"getType","(Ljakarta/el/ELContext;)Ljava/lang/Class;") => Op::JstlExpression,
    (IndexedValueExpression | IteratedValueExpression,"isReadOnly","(Ljakarta/el/ELContext;)Z") => Op::JstlExpression,
    (IndexedValueExpression | IteratedValueExpression,"getExpectedType","()Ljava/lang/Class;") => Op::JstlExpression,
    (IndexedValueExpression | IteratedValueExpression,"getExpressionString","()Ljava/lang/String;") => Op::JstlExpression,
    (IndexedValueExpression | IteratedValueExpression,"equals","(Ljava/lang/Object;)Z") => Op::JstlExpression,
    (IndexedValueExpression | IteratedValueExpression,"hashCode","()I") => Op::JstlExpression,
    (IndexedValueExpression | IteratedValueExpression,"isLiteralText","()Z") => Op::JstlExpression,
}

pub(super) fn emit<R: Read + Seek>(
    class: u32,
    method: &MethodRef,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let iterated = l.classes.builtin(class) == Some(Builtin::Servlet(IteratedValueExpression));
    let name = method.name.as_str();
    match name {
        "getItem" => return item(class, l, c),
        "<init>" => {
            c.extend([
                W::LocalGet(0),
                cast(class),
                W::LocalGet(1),
                set(class, 0),
                W::LocalGet(0),
                cast(class),
                W::LocalGet(2),
                W::Call(static_call(
                    class,
                    Builtin::Wrapper(Primitive::Int),
                    "valueOf",
                    "(I)Ljava/lang/Integer;",
                    l,
                )?),
                set(class, 1),
            ]);
        }
        "getExpectedType" => {
            let obj = l.classes.load_builtin(Builtin::Object);
            c.push(W::Call(l.class_mirror(obj).1));
        }
        "isLiteralText" => c.push(W::I32Const(0)),
        "equals" | "getExpressionString" | "hashCode" => {
            c.extend(get(class, 0, 0));
            if iterated {
                c.push(W::Call(virtual_call(
                    Builtin::Servlet(IteratedExpression),
                    "getValueExpression",
                    "()Ljakarta/el/ValueExpression;",
                    l,
                )?));
            }
            if name == "equals" {
                c.push(W::LocalGet(1));
            }
            c.push(W::Call(virtual_call(VALUE, name, &method.descriptor, l)?));
        }
        "getValue" if iterated => {
            c.extend(get(class, 0, 0));
            c.push(W::LocalGet(1));
            c.extend(get(class, 1, 0));
            c.push(W::Call(virtual_call(
                Builtin::Servlet(IteratedExpression),
                "getItem",
                ITEM,
                l,
            )?));
        }
        _ => {
            let base = if name == "setValue" { 3 } else { 2 };
            if !iterated {
                c.extend(get(class, 0, 0));
                c.extend([
                    W::LocalGet(1),
                    W::Call(virtual_call(VALUE, "getValue", GET, l)?),
                    W::LocalTee(base),
                    W::RefIsNull,
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                ]);
                nonnull(1, l, c);
                c.extend([
                    W::LocalGet(1),
                    W::I32Const(0),
                    W::Call(virtual_call(CONTEXT, "setPropertyResolved", "(Z)V", l)?),
                    W::LocalGet(1),
                    W::Call(virtual_call(
                        CONTEXT,
                        "getELResolver",
                        "()Ljakarta/el/ELResolver;",
                        l,
                    )?),
                    W::LocalGet(1),
                    W::LocalGet(base),
                ]);
                c.extend(get(class, 1, 0));
                if name == "setValue" {
                    c.push(W::LocalGet(2));
                }
                let descriptor = method.descriptor.replacen(
                    "Ljakarta/el/ELContext;",
                    "Ljakarta/el/ELContext;Ljava/lang/Object;Ljava/lang/Object;",
                    1,
                );
                c.extend([
                    W::Call(virtual_call(
                        Builtin::Servlet(ElResolver),
                        name,
                        &descriptor,
                        l,
                    )?),
                    W::Return,
                    W::End,
                ]);
            }
            match name {
                "setValue" => (),
                "isReadOnly" => c.push(W::I32Const(1)),
                _ => c.push(W::RefNull(NULL_REF)),
            }
            if !iterated {
                return Ok(vec![PAYLOAD]);
            }
        }
    }
    Ok(vec![])
}

fn item<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    // base, index and cursor are fields 2, 3 and 4. Local 3 is the current item.
    c.extend(get(class, 2, 0));
    c.extend([
        W::LocalTee(3),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(0),
        cast(class),
    ]);
    c.extend(get(class, 0, 0));
    c.extend([
        W::LocalGet(1),
        W::Call(virtual_call(VALUE, "getValue", GET, l)?),
        W::LocalTee(3),
        set(class, 2),
        W::LocalGet(3),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::RefNull(NULL_REF),
        W::Return,
        W::End,
        W::End,
    ]);
    c.extend(get(class, 4, 0));
    c.push(W::RefIsNull);
    c.extend(get(class, 3, 0));
    c.extend([
        W::LocalGet(2),
        W::I32GtS,
        W::I32Or,
        W::If(BlockType::Empty),
        W::LocalGet(0),
        cast(class),
    ]);
    cursor(class, l, c)?;
    c.extend([
        set(class, 4),
        W::LocalGet(0),
        cast(class),
        W::I32Const(0),
        set(class, 3),
        W::End,
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
    ]);
    c.extend(get(class, 4, 0));
    c.extend([
        W::Call(virtual_call(CURSOR, "hasNext", "()Z", l)?),
        W::I32Eqz,
        W::BrIf(1),
    ]);
    c.extend(get(class, 4, 0));
    c.extend([
        W::Call(virtual_call(CURSOR, "next", "()Ljava/lang/Object;", l)?),
        W::LocalSet(3),
        W::LocalGet(0),
        cast(class),
    ]);
    c.extend(get(class, 3, 0));
    c.extend([
        W::LocalTee(4),
        W::I32Const(1),
        W::I32Add,
        set(class, 3),
        W::LocalGet(4),
        W::LocalGet(2),
        W::I32Ne,
        W::BrIf(0),
        W::LocalGet(3),
        W::Return,
        W::End,
        W::End,
        W::RefNull(NULL_REF),
    ]);
    Ok(vec![PAYLOAD, ValType::I32, PAYLOAD])
}

fn cursor<R: Read + Seek>(class: u32, l: &mut Linker<R>, c: &mut Vec<W<'static>>) -> Result<()> {
    let enumeration = Builtin::Collections(C::Enumeration);
    let collection = Builtin::Collections(C::Collection);
    let map = Builtin::Collections(C::Map);
    let iter = "()Ljava/util/Iterator;";
    c.push(W::Block(BlockType::Result(PAYLOAD)));
    for ty in [Builtin::String, CURSOR, collection, enumeration, map] {
        let id = l.classes.load_builtin(ty);
        c.push(W::LocalGet(3));
        l.type_test(id, c);
        c.push(W::If(BlockType::Empty));
        if ty == Builtin::String {
            let (tokenizer, init) = collections::constructor(
                class,
                Builtin::Collections(C::StringTokenizer),
                "(Ljava/lang/String;Ljava/lang/String;)V",
                l,
            )?;
            c.extend([
                W::StructNewDefault(tokenizer),
                W::LocalTee(5),
                W::LocalGet(3),
            ]);
            c.extend(get(class, 1, 0));
            c.extend([W::Call(init), W::LocalGet(5)]);
        } else {
            c.push(W::LocalGet(3));
        }
        if ty == map {
            c.push(W::Call(virtual_call(
                map,
                "entrySet",
                "()Ljava/util/Set;",
                l,
            )?));
        }
        if ty == collection || ty == map {
            c.push(W::Call(virtual_call(collection, "iterator", iter, l)?));
        } else if ty != CURSOR {
            // Java 8 has no Enumeration.asIterator. From 9 on, honor
            // overrides on enumerations supplied by the application.
            if l.classes.target_release() < 9 {
                c.push(collections::enumeration_iterator(l));
            } else {
                c.push(W::Call(virtual_call(enumeration, "asIterator", iter, l)?));
            }
        }
        c.extend([W::Br(1), W::End]);
    }
    exceptions::throw_new_with_message(
        l.exception(Builtin::Servlet(ElException)),
        W::Call(word(
            "Don't know how to iterate over supplied items in forEach",
            l,
        )),
        c,
    );
    c.push(W::End);
    Ok(())
}
