//! Validation and canonical offsets shared by ZoneOffset factories.

use super::*;
use crate::{
    java::classfile::FieldRef,
    wasm::bytecode::{Value, boxing::Primitive},
};

const OFFSET: Builtin = ZoneOffset.builtin();
pub(super) const TOTAL: &str = "(I)Ljava/time/ZoneOffset;";
pub(super) const HOURS_MINUTES: &str = "(II)Ljava/time/ZoneOffset;";
pub(super) const HOURS_MINUTES_SECONDS: &str = "(III)Ljava/time/ZoneOffset;";

pub(super) fn parts<R: Read + Seek>(
    count: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    if count < 3 {
        let factory = instant::static_call(
            0,
            OFFSET,
            "ofHoursMinutesSeconds",
            HOURS_MINUTES_SECONDS,
            linker,
        )?;
        code.extend((0..count).map(W::LocalGet));
        code.extend((count..3).map(|_| W::I32Const(0)));
        code.push(W::Call(factory));
        return Ok(vec![]);
    }

    range(0, "hours", 18, linker, code)?;
    for (hour, part, sign) in [
        (W::I32LtS, W::I32GtS, "negative"),
        (W::I32GtS, W::I32LtS, "positive"),
    ] {
        code.extend([
            W::LocalGet(0),
            W::I32Const(0),
            hour,
            W::LocalGet(1),
            W::I32Const(0),
            part.clone(),
            W::LocalGet(2),
            W::I32Const(0),
            part,
            W::I32Or,
            W::I32And,
            W::If(BlockType::Empty),
        ]);
        let message = concat::word(
            &format!("Zone offset minutes and seconds must be {sign} because hours is {sign}"),
            linker,
        );
        throw_message(Builtin::DateTimeException, message, linker, code);
        code.push(W::End);
    }
    code.extend([
        W::LocalGet(0),
        W::I32Eqz,
        W::LocalGet(1),
        W::I32Const(0),
        W::I32LtS,
        W::LocalGet(2),
        W::I32Const(0),
        W::I32GtS,
        W::I32And,
        W::LocalGet(1),
        W::I32Const(0),
        W::I32GtS,
        W::LocalGet(2),
        W::I32Const(0),
        W::I32LtS,
        W::I32And,
        W::I32Or,
        W::I32And,
        W::If(BlockType::Empty),
    ]);
    let message = concat::word(
        "Zone offset minutes and seconds must have the same sign",
        linker,
    );
    throw_message(Builtin::DateTimeException, message, linker, code);
    code.push(W::End);
    range(1, "minutes", 59, linker, code)?;
    range(2, "seconds", 59, linker, code)?;
    let factory = instant::static_call(0, OFFSET, "ofTotalSeconds", TOTAL, linker)?;
    code.extend([
        W::LocalGet(0),
        W::I32Const(3600),
        W::I32Mul,
        W::LocalGet(1),
        W::I32Const(60),
        W::I32Mul,
        W::I32Add,
        W::LocalGet(2),
        W::I32Add,
        W::Call(factory),
    ]);
    Ok(vec![PAYLOAD])
}

fn range<R: Read + Seek>(
    local: u32,
    part: &str,
    limit: i32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    const MESSAGE: u32 = 3;
    outside(local, limit, code);
    let string = linker.runtime_string();
    let chars = linker.classes.load("[C")?;
    code.push(W::Call(concat::word(
        &format!("Zone offset {part} not in valid range: value "),
        linker,
    )));
    concat::argument_chars(
        concat::Argument::Primitive(Primitive::Int),
        local,
        string,
        chars,
        linker,
        code,
    )?;
    code.extend([
        W::StructNew(string),
        W::Call(concat::word(
            &format!(" is not in the range -{limit} to {limit}"),
            linker,
        )),
        W::Call(linker.concatenate_strings(3)),
        W::LocalSet(MESSAGE),
    ]);
    exceptions::throw_new_with_message(
        linker.exception(Builtin::DateTimeException),
        W::LocalGet(MESSAGE),
        code,
    );
    code.push(W::End);
    Ok(())
}

pub(super) fn seconds<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const INDEX: u32 = 1;
    const RESULT: u32 = 2;
    const CACHE_STEP: i32 = 15 * 60;
    let class = linker.builtin_instance(OFFSET);
    outside(0, abi::MAX_OFFSET, code);
    let message = concat::word("Zone offset not in valid range: -18:00 to +18:00", linker);
    throw_message(Builtin::DateTimeException, message, linker, code);
    code.push(W::End);
    for (name, seconds) in [
        ("UTC", 0),
        ("MIN", -abi::MAX_OFFSET),
        ("MAX", abi::MAX_OFFSET),
    ] {
        let field = linker.constant_field(
            0,
            &FieldRef {
                class: OFFSET.name().into(),
                name: name.into(),
                descriptor: "Ljava/time/ZoneOffset;".into(),
            },
            true,
        )?;
        code.extend([
            W::LocalGet(0),
            W::I32Const(seconds),
            W::I32Eq,
            W::If(BlockType::Empty),
            W::Call(linker.initialize(class)),
            W::GlobalGet(field.index),
            W::Return,
            W::End,
        ]);
    }

    code.extend([
        W::LocalGet(0),
        W::I32Const(CACHE_STEP),
        W::I32RemS,
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::StructNew(class),
        W::Return,
        W::End,
    ]);
    let array = linker.classes.load("[Ljava/time/ZoneOffset;")?;
    let cache = linker.builtin_global("java/time/ZoneOffset/secondsCache", Value::Ref(array));
    code.extend([
        W::GlobalGet(cache),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::I32Const(2 * abi::MAX_OFFSET / CACHE_STEP + 1),
        W::ArrayNewDefault(array),
        W::GlobalSet(cache),
        W::End,
        W::LocalGet(0),
        W::I32Const(abi::MAX_OFFSET),
        W::I32Add,
        W::I32Const(CACHE_STEP),
        W::I32DivU,
        W::LocalSet(INDEX),
        W::GlobalGet(cache),
        cast(array),
        W::LocalGet(INDEX),
        W::ArrayGet(array),
        W::LocalTee(RESULT),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::GlobalGet(cache),
        cast(array),
        W::LocalGet(INDEX),
        W::LocalGet(0),
        W::StructNew(class),
        W::LocalTee(RESULT),
        W::ArraySet(array),
        W::End,
        W::LocalGet(RESULT),
    ]);
    Ok(vec![ValType::I32, PAYLOAD])
}

fn outside(local: u32, limit: i32, code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalGet(local),
        W::I32Const(-limit),
        W::I32LtS,
        W::LocalGet(local),
        W::I32Const(limit),
        W::I32GtS,
        W::I32Or,
        W::If(BlockType::Empty),
    ]);
}
