//! Conversion between GregorianCalendar and java.time.

use super::*;
use crate::wasm::bytecode::{exceptions::TAG, language, zoned_date_time};

const ZONED: Builtin = zoned_date_time::Class::Zoned.builtin();
const TIME_ZONE: Builtin = Builtin::LegacyTimeZone(legacy_time_zone::Class::Zone);
const MATH: Builtin = Builtin::Language(language::Class::Math);
const CALENDAR: Builtin = Builtin::Calendar(Class::Calendar);
const GREGORIAN: Builtin = Builtin::Calendar(Class::Gregorian);
const TO_ZONED: &str = "(Ljava/time/Instant;Ljava/time/ZoneId;)Ljava/time/ZonedDateTime;";

pub(super) fn from<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const ZONE: u32 = 1;
    const VALUE: u32 = 2;
    const CAUSE: u32 = 3;
    const DETAIL: u32 = 4;
    let class = linker.builtin_instance(GREGORIAN);
    let date = linker.builtin_instance(Builtin::Date);
    let get_zone = virtual_call(ZONED, "getZone", "()Ljava/time/ZoneId;", linker)?;
    let time_zone = static_call(
        class,
        TIME_ZONE,
        "getTimeZone",
        "(Ljava/time/ZoneId;)Ljava/util/TimeZone;",
        linker,
    )?;
    let cutover = virtual_call(
        GREGORIAN,
        "setGregorianChange",
        "(Ljava/util/Date;)V",
        linker,
    )?;
    let first_day = virtual_call(CALENDAR, "setFirstDayOfWeek", "(I)V", linker)?;
    let first_week = virtual_call(CALENDAR, "setMinimalDaysInFirstWeek", "(I)V", linker)?;
    let set_time = virtual_call(CALENDAR, "setTimeInMillis", "(J)V", linker)?;
    let seconds = virtual_call(ZONED, "toEpochSecond", "()J", linker)?;
    let nanos = virtual_call(ZONED, "getNano", "()I", linker)?;
    let multiply = static_call(class, MATH, "multiplyExact", "(JJ)J", linker)?;
    let add = static_call(class, MATH, "addExact", "(JJ)J", linker)?;

    check_input(linker, code);
    code.extend([
        W::LocalGet(0),
        W::Call(get_zone),
        W::Call(time_zone),
        W::LocalSet(ZONE),
    ]);
    initialize(None, ZONE, false, linker, code)?;
    code.push(W::LocalGet(ZONE));
    protected::new_instance(class, code);
    code.extend([
        W::LocalTee(VALUE),
        W::I64Const(i64::MIN),
        crate::wasm::bytecode::date::EMPTY_PENDING,
        W::StructNew(date),
        W::Call(cutover),
        W::LocalGet(VALUE),
        W::I32Const(2),
        W::Call(first_day),
        W::LocalGet(VALUE),
        W::I32Const(4),
        W::Call(first_week),
        W::Block(BlockType::Empty),
    ]);

    exceptions::open_catch(code);
    code.extend([
        W::LocalGet(VALUE),
        W::LocalGet(0),
        W::Call(seconds),
        W::I64Const(1_000),
        W::Call(multiply),
        W::LocalGet(0),
        W::Call(nanos),
        W::I32Const(1_000_000),
        W::I32DivU,
        W::I64ExtendI32U,
        W::Call(add),
        W::Call(set_time),
        W::Br(2),
    ]);
    exceptions::close_catch(code);
    let arithmetic = linker.exception(Builtin::ArithmeticException);
    let argument = linker.exception(Builtin::IllegalArgumentException);
    let text = virtual_call(
        Builtin::Throwable,
        "toString",
        "()Ljava/lang/String;",
        linker,
    )?;
    code.extend([
        W::LocalTee(CAUSE),
        W::RefTestNonNull(HeapType::Concrete(arithmetic)),
        W::If(BlockType::Empty),
        W::LocalGet(CAUSE),
        W::Call(text),
        W::LocalSet(DETAIL),
    ]);
    code.extend(exceptions::new_throwable(
        argument,
        W::LocalGet(CAUSE),
        W::LocalGet(DETAIL),
        true,
    ));
    code.extend([
        W::Throw(TAG),
        W::End,
        W::LocalGet(CAUSE),
        W::Throw(TAG),
        W::End,
        W::LocalGet(VALUE),
    ]);
    Ok(vec![PAYLOAD; 4])
}

pub(super) fn to<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let get_time = virtual_call(CALENDAR, "getTimeInMillis", "()J", linker)?;
    let instant = static_call(
        class,
        Builtin::Instant,
        "ofEpochMilli",
        "(J)Ljava/time/Instant;",
        linker,
    )?;
    let get_zone = virtual_call(CALENDAR, "getTimeZone", "()Ljava/util/TimeZone;", linker)?;
    let zone = virtual_call(TIME_ZONE, "toZoneId", "()Ljava/time/ZoneId;", linker)?;
    let convert = static_call(class, ZONED, "ofInstant", TO_ZONED, linker)?;
    code.extend([
        W::LocalGet(0),
        W::Call(get_time),
        W::Call(instant),
        W::LocalGet(0),
        W::Call(get_zone),
        W::Call(zone),
        W::Call(convert),
    ]);
    Ok(())
}

fn check_input<R: Read + Seek>(linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    if linker.classes.target_release() < 17 {
        nonnull(0, linker, code);
    } else {
        code.extend([W::LocalGet(0), W::RefIsNull, W::If(BlockType::Empty)]);
        let parameter = if linker.classes.target_release() == 17 {
            "<parameter1>"
        } else {
            "zdt"
        };
        let detail = word(
            &format!(
                "Cannot invoke \"java.time.ZonedDateTime.getZone()\" because \"{parameter}\" is null"
            ),
            linker,
        );
        exceptions::throw_new_with_message(
            linker.exception(Builtin::NullPointerException),
            W::Call(detail),
            code,
        );
        code.push(W::End);
    }
}
