//! Read only the guest fields requested by a date/time conversion.
use super::*;
use crate::wasm::bytecode::{
    calendar, instant, legacy_time_zone, temporal, zoned_date_time::Class as Zone,
};
use W::*;
use abi::date::*;

const CAL: Builtin = Builtin::Calendar(calendar::Class::Calendar);
const ACCESSOR: Builtin = Builtin::Temporal(temporal::Class::Accessor);
const ZONE_ID: Builtin = Builtin::ZonedDateTime(Zone::ZoneId);
const QUERIES: Builtin = Builtin::ZonedDateTime(Zone::Queries);

fn query<R: Read + Seek>(
    a: &Argument,
    name: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.extend([
        LocalGet(a.arg),
        Call(instant::static_call(
            a.caller,
            QUERIES,
            name,
            "()Ljava/time/temporal/TemporalQuery;",
            linker,
        )?),
        Call(virtual_call(
            ACCESSOR,
            "query",
            "(Ljava/time/temporal/TemporalQuery;)Ljava/lang/Object;",
            linker,
        )?),
    ]);
    Ok(())
}

pub(super) fn argument<R: Read + Seek>(
    a: &Argument,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let empty = BlockType::Empty;
    let date = linker.classes.load_builtin(Builtin::Date);
    let time = linker.classes.load_builtin(Builtin::LocalTime);
    let cal = linker.classes.load_builtin(CAL);
    let accessor = linker.classes.load_builtin(ACCESSOR);
    let store = linker.import(Import::FormatterField);
    code.extend([
        LocalGet(a.mode),
        I32Const(abi::DATE_TIME),
        I32And,
        If(empty),
    ]);
    for (class, owner, method, tag) in [
        (date, Builtin::Date, "getTime", abi::LONG),
        (time, Builtin::LocalTime, "toNanoOfDay", abi::LOCAL_TIME),
    ] {
        code.extend([
            LocalGet(a.arg),
            RefTestNonNull(HeapType::Concrete(class)),
            If(empty),
            I32Const(tag),
            LocalSet(a.kind),
            LocalGet(a.arg),
            Call(virtual_call(owner, method, "()J", linker)?),
            LocalSet(a.bits),
            Br(2),
            End,
        ]);
    }
    let get = virtual_call(CAL, "get", "(I)I", linker)?;
    let supported = virtual_call(
        ACCESSOR,
        "isSupported",
        "(Ljava/time/temporal/TemporalField;)Z",
        linker,
    )?;
    let get_int = virtual_call(
        ACCESSOR,
        "get",
        "(Ljava/time/temporal/TemporalField;)I",
        linker,
    )?;
    let get_long = virtual_call(
        ACCESSOR,
        "getLong",
        "(Ljava/time/temporal/TemporalField;)J",
        linker,
    )?;
    code.extend([
        LocalGet(a.arg),
        RefTestNonNull(HeapType::Concrete(cal)),
        If(empty),
    ]);
    // Calendar's month starts at zero and its Sunday is day one. Keep these
    // values in Calendar units until rendering on the host.
    for (field, index) in [
        (YEAR, 1),
        (ISO_YEAR, 1),
        (MONTH, 2),
        (DAY, 5),
        (ORDINAL, 6),
        (WEEKDAY, 7),
        (AM_PM, 9),
        (CLOCK, 10),
        (HOUR, 11),
        (MINUTE, 12),
        (SECOND, 13),
        (MILLI, 14),
        (NANO, 14),
        (OFFSET, 15),
    ] {
        code.extend([
            LocalGet(a.mode),
            I32Const(1 << field),
            I32And,
            If(empty),
            LocalGet(a.handle),
            RefAsNonNull,
            I32Const(field as i32),
            LocalGet(a.arg),
            I32Const(index),
            Call(get),
        ]);
        if field == OFFSET {
            code.extend([
                LocalGet(a.arg),
                I32Const(16),
                Call(get),
                I32Add,
                I32Const(1000),
                I32DivS,
            ]);
        }
        code.extend([I64ExtendI32S, Call(store), End]);
    }
    let zone = Builtin::LegacyTimeZone(legacy_time_zone::Class::Zone);
    code.extend([
        LocalGet(a.mode),
        I32Const((1 << EPOCH) | (1 << ZONE)),
        I32And,
        If(empty),
        LocalGet(a.arg),
        Call(virtual_call(CAL, "getTimeInMillis", "()J", linker)?),
        LocalSet(a.bits),
        End,
        LocalGet(a.mode),
        I32Const(1 << ZONE),
        I32And,
        If(empty),
        LocalGet(a.arg),
        Call(virtual_call(
            CAL,
            "getTimeZone",
            "()Ljava/util/TimeZone;",
            linker,
        )?),
        Call(virtual_call(zone, "getID", "()Ljava/lang/String;", linker)?),
    ]);
    code.extend(super::super::backing(a.string, a.chars));
    code.extend([
        LocalSet(a.text),
        End,
        I32Const(abi::CALENDAR),
        LocalSet(a.kind),
        Br(2),
        End,
        LocalGet(a.arg),
    ]);
    linker.type_test(accessor, code);
    // Leave the kind as OBJECT on a missing field to produce the standard
    // IllegalFormatConversionException with the original argument class.
    // A formatter may be the first code to use ChronoField. Resolve its
    // constants before passing them to TemporalAccessor.get.
    let chrono = linker.classes.load_builtin(Builtin::ChronoField);
    code.extend([I32Eqz, BrIf(1), Call(linker.initialize(chrono))]);
    exceptions::open_catch(code);
    for (field, name) in [
        (YEAR, "YEAR_OF_ERA"),
        (ISO_YEAR, "YEAR_OF_ERA"),
        (MONTH, "MONTH_OF_YEAR"),
        (DAY, "DAY_OF_MONTH"),
        (ORDINAL, "DAY_OF_YEAR"),
        (WEEKDAY, "DAY_OF_WEEK"),
        (HOUR, "HOUR_OF_DAY"),
        (MINUTE, "MINUTE_OF_HOUR"),
        (SECOND, "SECOND_OF_MINUTE"),
        (MILLI, "MILLI_OF_SECOND"),
        (NANO, "NANO_OF_SECOND"),
        (AM_PM, "AMPM_OF_DAY"),
        (CLOCK, "CLOCK_HOUR_OF_AMPM"),
        (OFFSET, "OFFSET_SECONDS"),
        (EPOCH, "INSTANT_SECONDS"),
    ] {
        let key = linker.object_constant(Builtin::ChronoField, name).index;
        code.extend([LocalGet(a.mode), I32Const(1 << field), I32And, If(empty)]);
        if field == ISO_YEAR {
            let iso = linker
                .classes
                .load_builtin(Builtin::ZonedDateTime(Zone::IsoChronology));
            let year = linker.object_constant(Builtin::ChronoField, "YEAR").index;
            query(a, "chronology", linker, code)?;
            code.extend([
                RefTestNonNull(HeapType::Concrete(iso)),
                If(BlockType::Result(PAYLOAD)),
                GlobalGet(year),
                Else,
                GlobalGet(key),
                End,
            ]);
        } else {
            code.push(GlobalGet(key));
        }
        code.push(LocalSet(a.scratch));
        if field == NANO {
            code.push(Block(empty));
            exceptions::open_catch(code);
        }
        code.extend([LocalGet(a.handle), RefAsNonNull, I32Const(field as i32)]);
        if field != MILLI {
            code.extend([LocalGet(a.arg), LocalGet(a.scratch)]);
        }
        // Only epoch conversions use getLong, including milliseconds in %tQ.
        // get() performs the accessor's own validation and may be overridden.
        match field {
            EPOCH => code.push(Call(get_long)),
            MILLI => code.extend([
                LocalGet(a.mode),
                I32Const(1 << EPOCH),
                I32And,
                If(BlockType::Result(ValType::I64)),
                // The receiver and field must be pushed inside each branch.
                LocalGet(a.arg),
                LocalGet(a.scratch),
                Call(get_long),
                Else,
                LocalGet(a.arg),
                LocalGet(a.scratch),
                Call(get_int),
                I64ExtendI32S,
                End,
            ]),
            _ => code.extend([Call(get_int), I64ExtendI32S]),
        }
        code.push(Call(store));
        if field == NANO {
            // %tN falls back only for UnsupportedTemporalTypeException.
            code.push(Br(2));
            exceptions::close_catch(code);
            let unsupported = linker
                .classes
                .load_builtin(Zone::UnsupportedField.builtin());
            code.push(LocalTee(a.scratch));
            linker.type_test(unsupported, code);
            let milli = linker.object_constant(Builtin::ChronoField, "MILLI_OF_SECOND");
            code.extend([
                I32Eqz,
                If(empty),
                LocalGet(a.scratch),
                Throw(TAG),
                End,
                LocalGet(a.handle),
                RefAsNonNull,
                I32Const(NANO as i32),
                LocalGet(a.arg),
                GlobalGet(milli.index),
                Call(get_int),
                I32Const(1_000_000),
                I32Mul,
                I64ExtendI32S,
                Call(store),
                End,
            ]);
        }
        code.push(End); // requested field
    }
    code.extend([
        RefNull(NULL_REF),
        LocalSet(a.text),
        LocalGet(a.mode),
        I32Const(1 << ZONE),
        I32And,
        If(empty),
    ]);
    query(a, "zone", linker, code)?;
    let seconds = linker
        .object_constant(Builtin::ChronoField, "INSTANT_SECONDS")
        .index;
    code.extend([
        LocalTee(a.text),
        RefIsNull,
        BrIf(4),
        LocalGet(a.text),
        Call(virtual_call(
            ZONE_ID,
            "getId",
            "()Ljava/lang/String;",
            linker,
        )?),
    ]);
    code.extend(super::super::backing(a.string, a.chars));
    code.extend([
        LocalSet(a.text),
        LocalGet(a.arg),
        GlobalGet(seconds),
        Call(supported),
        If(BlockType::Result(ValType::I64)),
        LocalGet(a.arg),
        GlobalGet(seconds),
        Call(get_long),
        Else,
        I64Const(i64::MIN),
        End,
        LocalSet(a.bits),
        End,
        I32Const(abi::TEMPORAL),
        LocalSet(a.kind),
        Br(3),
    ]);
    exceptions::close_catch(code);
    // Only DateTimeException becomes IllegalFormatConversionException.
    let date_error = linker.classes.load_builtin(Builtin::DateTimeException);
    code.push(LocalTee(a.scratch));
    linker.type_test(date_error, code);
    code.extend([BrIf(1), LocalGet(a.scratch), Throw(TAG), End]);
    Ok(())
}
