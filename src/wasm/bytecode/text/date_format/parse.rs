//! DateFormat's Java parsing API and native pattern parser adapter.

use super::*;
use crate::wasm::bytecode::{calendar, instant};

const INDEX: u32 = 0;
const ERROR: u32 = 1;

pub(super) fn object<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    code.extend([
        W::LocalGet(0),
        W::LocalGet(1),
        W::LocalGet(2),
        W::Call(virtual_call(
            DateFormat.builtin(),
            "parse",
            WITH_POSITION,
            linker,
        )?),
    ]);
    Ok(vec![])
}

pub(super) fn one<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const POS: u32 = 2;
    const RESULT: u32 = 3;
    let position = linker.builtin_instance(ParsePosition.builtin());
    let init = constructor(class, ParsePosition.builtin(), position, "(I)V", linker)?;
    let call = virtual_call(DateFormat.builtin(), "parse", WITH_POSITION, linker)?;
    code.extend([
        W::StructNewDefault(position),
        W::LocalTee(POS),
        W::I32Const(0),
        W::Call(init),
        W::LocalGet(0),
        W::LocalGet(1),
        W::LocalGet(POS),
        W::Call(call),
        W::LocalSet(RESULT),
    ]);
    read(position, POS, INDEX, code);
    code.extend([W::I32Eqz, W::If(BlockType::Empty)]);
    let exception = linker.builtin_instance(ParseException.builtin());
    let init = constructor(
        class,
        ParseException.builtin(),
        exception,
        "(Ljava/lang/String;I)V",
        linker,
    )?;
    code.extend([
        W::StructNewDefault(exception),
        W::LocalTee(RESULT),
        W::Call(concat::word("Unparseable date: \"", linker)),
        W::LocalGet(1),
        W::Call(concat::word("\"", linker)),
        W::Call(linker.concatenate_strings(3)),
    ]);
    read(position, POS, ERROR, code);
    code.extend([
        W::Call(init),
        W::LocalGet(RESULT),
        W::Throw(TAG),
        W::End,
        W::LocalGet(RESULT),
    ]);
    Ok(vec![PAYLOAD; 2])
}

pub(super) fn position<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const CAL: u32 = 3;
    const VALUE: u32 = 4;
    const END: u32 = 5;
    const FAILURE: u32 = 6;
    const ZONE: u32 = 7;
    let position = linker.classes.load_builtin(ParsePosition.builtin());
    let string = linker.runtime_string();
    let chars = linker.classes.load("[C")?;
    let date = linker.builtin_instance(Builtin::Date);
    let calendar_class = linker.classes.load_builtin(CALENDAR_TYPE);
    for argument in [2, 1] {
        nonnull(argument, linker, code);
    }
    calendar_ref(CAL, linker, code);
    read(class, 0, PROGRAM, code);
    code.push(W::RefAsNonNull);
    code.extend(standard::text(1, string, chars));
    read(calendar_class, CAL, calendar::STATE, code);
    code.push(W::RefAsNonNull);
    read(position, 2, INDEX, code);
    read(class, 0, CENTURY_START, code);
    read(class, 0, CENTURY_YEAR, code);
    code.extend([
        W::Call(linker.import(Import::LegacyDateParse)),
        W::LocalSet(ZONE),
        W::LocalSet(FAILURE),
        W::LocalSet(END),
        W::LocalSet(VALUE),
        W::LocalGet(FAILURE),
        W::I32Const(-3),
        W::I32Eq,
        W::If(BlockType::Empty),
    ]);
    if linker.classes.target_release() >= 17 {
        throw_message(
            Builtin::NullPointerException,
            W::Call(concat::word(
                r#"Cannot invoke "String.length()" because "data[i]" is null"#,
                linker,
            )),
            linker,
            code,
        );
    } else {
        code.extend(exceptions::throw_new(
            linker.exception(Builtin::NullPointerException),
        ));
    }
    code.extend([
        W::End,
        W::LocalGet(FAILURE),
        W::I32Const(-2),
        W::I32Eq,
        W::If(BlockType::Empty),
        W::LocalGet(1),
        W::LocalGet(END),
        W::Call(virtual_call(Builtin::String, "charAt", "(I)C", linker)?),
        W::Drop,
        W::Unreachable,
        W::End,
        W::LocalGet(ZONE),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    let timezone = Builtin::LegacyTimeZone(super::super::super::legacy_time_zone::Class::Zone);
    let get_zone = instant::static_call(
        class,
        timezone,
        "getTimeZone",
        "(Ljava/lang/String;)Ljava/util/TimeZone;",
        linker,
    )?;
    let set_zone = virtual_call(CALENDAR_TYPE, "setTimeZone", ZONE_SET, linker)?;
    code.extend([
        W::LocalGet(CAL),
        W::LocalGet(ZONE),
        cast(chars),
        W::StructNew(string),
        W::Call(get_zone),
        W::Call(set_zone),
        W::End,
        W::LocalGet(FAILURE),
        W::I32Const(-1),
        W::I32Ne,
        W::If(BlockType::Empty),
    ]);
    put(position, 2, ERROR, W::LocalGet(FAILURE), code);
    code.extend([W::RefNull(NULL_REF), W::Return, W::End]);
    put(position, 2, INDEX, W::LocalGet(END), code);
    code.extend([
        W::LocalGet(VALUE),
        crate::wasm::bytecode::date::EMPTY_PENDING,
        W::StructNew(date),
    ]);
    Ok(vec![
        PAYLOAD,
        ValType::I64,
        ValType::I32,
        ValType::I32,
        PAYLOAD,
    ])
}

pub(super) fn century<R: Read + Seek>(
    class: u32,
    set: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    if set {
        const CAL: u32 = 2;
        const TIME: u32 = 3;
        const YEAR: u32 = 4;
        nonnull(1, linker, code);
        calendar_ref(CAL, linker, code);
        read(class, 0, PROGRAM, code);
        code.push(W::RefAsNonNull);
        let calendar = linker.classes.load_builtin(CALENDAR_TYPE);
        read(calendar, CAL, calendar::STATE, code);
        code.extend([
            W::RefAsNonNull,
            W::LocalGet(1),
            W::Call(virtual_call(Builtin::Date, "getTime", "()J", linker)?),
            W::Call(linker.import(Import::DateCentury)),
            W::LocalSet(YEAR),
            W::LocalSet(TIME),
        ]);
        put(class, 0, CENTURY_START, W::LocalGet(TIME), code);
        put(class, 0, CENTURY_YEAR, W::LocalGet(YEAR), code);
        return Ok(vec![PAYLOAD, ValType::I64, ValType::I32]);
    }

    read(class, 0, CENTURY_YEAR, code);
    code.extend([
        W::I32Const(i32::MIN),
        W::I32Eq,
        W::If(BlockType::Result(ValType::I64)),
    ]);
    read(class, 0, PROGRAM, code);
    code.extend([
        W::RefAsNonNull,
        W::RefNull(HeapType::Abstract {
            shared: false,
            ty: AbstractHeapType::Extern,
        }),
        W::I64Const(0),
        W::Call(linker.import(Import::DateCentury)),
        W::Drop,
        W::Else,
    ]);
    read(class, 0, CENTURY_START, code);
    let date = linker.builtin_instance(Builtin::Date);
    code.extend([
        W::End,
        crate::wasm::bytecode::date::EMPTY_PENDING,
        W::StructNew(date),
    ]);
    Ok(vec![])
}

fn calendar_ref<R: Read + Seek>(local: u32, linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    let base = linker.classes.load_builtin(DateFormat.builtin());
    read(base, 0, CALENDAR, code);
    code.push(W::LocalSet(local));
    nonnull(local, linker, code);
}
