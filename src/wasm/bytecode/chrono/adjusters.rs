//! Standard calendar adjusters driven by the receiver's own Temporal methods.

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, HeapType, Instruction as W, ValType};

use crate::java::classfile::{BRIDGE, PUBLIC, STATIC, SYNTHETIC};

use super::{ACCESSOR, Builtin, FIELD_RANGE, PLUS, TEMPORAL, WITH, word};
use crate::wasm::bytecode::{
    Body,
    concat::object_string,
    documents::{field, nonnull, virtual_call},
    exceptions::{self, PAYLOAD, TAG},
    instant::static_call,
    link::Linker,
    local_date, temporal,
};

use super::local::{HIJRAH, JAPANESE, MINGUO, THAI};
const YEAR: Builtin = Builtin::LocalDate(local_date::Class::Year);
const YEAR_MONTH: Builtin = Builtin::LocalDate(local_date::Class::YearMonth);
const MONTH: Builtin = Builtin::LocalDate(local_date::Class::Month);
const MONTH_DAY: Builtin = Builtin::LocalDate(local_date::Class::MonthDay);
const DATE: Builtin = Builtin::LocalDate(local_date::Class::Date);
const CHRONO_DATE: Builtin = Builtin::LocalDate(local_date::Class::Chrono);
const DOW: Builtin = Builtin::LocalDate(local_date::Class::DayOfWeek);
const ADJUSTER: Builtin = Builtin::Temporal(temporal::Class::Adjuster);
const FACTORY: &str = "()Ljava/time/temporal/TemporalAdjuster;";
const WEEKDAY: &str = "(Ljava/time/DayOfWeek;)Ljava/time/temporal/TemporalAdjuster;";
const ORDINAL: &str = "(ILjava/time/DayOfWeek;)Ljava/time/temporal/TemporalAdjuster;";
const APPLY: &str = "(Ljava/time/temporal/Temporal;)Ljava/time/temporal/Temporal;";
const DATE_WITH: &str = "(Ljava/time/temporal/TemporalAdjuster;)Ljava/time/LocalDate;";
const TIME_WITH: &str = "(Ljava/time/temporal/TemporalAdjuster;)Ljava/time/LocalTime;";
const DATE_TIME_WITH: &str = "(Ljava/time/temporal/TemporalAdjuster;)Ljava/time/LocalDateTime;";
const TEMPORAL_WITH: &str = "(Ljava/time/temporal/TemporalAdjuster;)Ljava/time/temporal/Temporal;";
const CHRONO_DATE_WITH: &str =
    "(Ljava/time/temporal/TemporalAdjuster;)Ljava/time/chrono/ChronoLocalDate;";
const CHRONO_DATE_TIME_WITH: &str =
    "(Ljava/time/temporal/TemporalAdjuster;)Ljava/time/chrono/ChronoLocalDateTime;";

pub(in crate::wasm::bytecode) const FIELDS: &[ValType] =
    &[ValType::I32, ValType::I32, ValType::I32, PAYLOAD];

use Builtin::{
    ChronoLocalDateTime, LocalDateTime, LocalTime, TemporalAdjusterValue, TemporalAdjusters,
};
type Class = Builtin;

#[derive(Clone, Copy, Eq, PartialEq)]
pub(in crate::wasm::bytecode) enum Operation {
    FirstMonth,
    LastMonth,
    NextMonth,
    FirstYear,
    LastYear,
    NextYear,
    InMonth,
    Next,
    NextOrSame,
    Previous,
    PreviousOrSame,
}

const PERIOD_OPERATIONS: [Operation; 6] = [
    Operation::FirstMonth,
    Operation::LastMonth,
    Operation::NextMonth,
    Operation::FirstYear,
    Operation::LastYear,
    Operation::NextYear,
];
const RELATIVE_OPERATIONS: [Operation; 4] = [
    Operation::Next,
    Operation::NextOrSame,
    Operation::Previous,
    Operation::PreviousOrSame,
];

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    DateOperator,
    Factory(Operation, Option<u32>, Option<i32>),
    Adjust,
    WeekdayFrom,
    With(bool),
    ApplyThis,
}

impl Method {
    runtime_methods! {
        [pub(in crate::wasm::bytecode) fn] class, name, descriptor => Self;
        (TemporalAdjusters, "ofDateAdjuster", "(Ljava/util/function/UnaryOperator;)Ljava/time/temporal/TemporalAdjuster;") => Self::DateOperator,
        (TemporalAdjusters, "firstDayOfMonth", FACTORY) => Self::Factory(Operation::FirstMonth, None, None),
        (TemporalAdjusters, "lastDayOfMonth", FACTORY) => Self::Factory(Operation::LastMonth, None, None),
        (TemporalAdjusters, "firstDayOfNextMonth", FACTORY) => Self::Factory(Operation::NextMonth, None, None),
        (TemporalAdjusters, "firstDayOfYear", FACTORY) => Self::Factory(Operation::FirstYear, None, None),
        (TemporalAdjusters, "lastDayOfYear", FACTORY) => Self::Factory(Operation::LastYear, None, None),
        (TemporalAdjusters, "firstDayOfNextYear", FACTORY) => Self::Factory(Operation::NextYear, None, None),
        (TemporalAdjusters, "firstInMonth", WEEKDAY) => Self::Factory(Operation::InMonth, Some(0), Some(1)),
        (TemporalAdjusters, "lastInMonth", WEEKDAY) => Self::Factory(Operation::InMonth, Some(0), Some(-1)),
        (TemporalAdjusters, "dayOfWeekInMonth", ORDINAL) => Self::Factory(Operation::InMonth, Some(1), None),
        (TemporalAdjusters, "next", WEEKDAY) => Self::Factory(Operation::Next, Some(0), None),
        (TemporalAdjusters, "nextOrSame", WEEKDAY) => Self::Factory(Operation::NextOrSame, Some(0), None),
        (TemporalAdjusters, "previous", WEEKDAY) => Self::Factory(Operation::Previous, Some(0), None),
        (TemporalAdjusters, "previousOrSame", WEEKDAY) => Self::Factory(Operation::PreviousOrSame, Some(0), None),
        (TemporalAdjusterValue, "adjustInto", APPLY) => Self::Adjust,
        (DOW, "from", "(Ljava/time/temporal/TemporalAccessor;)Ljava/time/DayOfWeek;") => Self::WeekdayFrom,
        (TEMPORAL, "with", TEMPORAL_WITH) => Self::With(false),
        (YEAR, "with", "(Ljava/time/temporal/TemporalAdjuster;)Ljava/time/Year;") => Self::With(false),
        (YEAR_MONTH, "with", "(Ljava/time/temporal/TemporalAdjuster;)Ljava/time/YearMonth;") => Self::With(false),
        (YEAR | YEAR_MONTH | DATE | LocalTime | LocalDateTime, "with", TEMPORAL_WITH) => Self::With(true),
        (CHRONO_DATE | ChronoLocalDateTime, "with", TEMPORAL_WITH) => Self::With(true),
        (DATE, "with", DATE_WITH | CHRONO_DATE_WITH) => Self::With(descriptor != DATE_WITH),
        (MINGUO | THAI | JAPANESE | HIJRAH, "with", TEMPORAL_WITH | CHRONO_DATE_WITH) => Self::With(true),
        (MINGUO, "with", "(Ljava/time/temporal/TemporalAdjuster;)Ljava/time/chrono/MinguoDate;") => Self::With(false),
        (HIJRAH, "with", "(Ljava/time/temporal/TemporalAdjuster;)Ljava/time/chrono/HijrahDate;") => Self::With(false),
        (JAPANESE, "with", "(Ljava/time/temporal/TemporalAdjuster;)Ljava/time/chrono/JapaneseDate;") => Self::With(false),
        (THAI, "with", "(Ljava/time/temporal/TemporalAdjuster;)Ljava/time/chrono/ThaiBuddhistDate;") => Self::With(false),
        (CHRONO_DATE, "with", CHRONO_DATE_WITH) => Self::With(false),
        (LocalTime, "with", TIME_WITH) => Self::With(false),
        (LocalDateTime, "with", DATE_TIME_WITH | CHRONO_DATE_TIME_WITH) => Self::With(descriptor != DATE_TIME_WITH),
        (ChronoLocalDateTime, "with", CHRONO_DATE_TIME_WITH) => Self::With(false),
        (YEAR | YEAR_MONTH | MONTH | MONTH_DAY | DATE | CHRONO_DATE | ChronoLocalDateTime | LocalTime | LocalDateTime, "adjustInto", APPLY) => Self::ApplyThis,
    }

    pub(in crate::wasm::bytecode) fn signatures(
        builtin: Builtin,
    ) -> impl Iterator<Item = (&'static str, &'static str)> {
        Self::operation_signatures(builtin)
    }

    pub(in crate::wasm::bytecode) fn access(self) -> u16 {
        PUBLIC
            | match self {
                Self::DateOperator | Self::Factory(..) | Self::WeekdayFrom => STATIC,
                Self::With(true) => BRIDGE | SYNTHETIC,
                _ => 0,
            }
    }
}

fn constant<R: Read + Seek>(
    kind: Builtin,
    name: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let class = linker.classes.load_builtin(kind);
    code.extend([
        W::Call(linker.initialize(class)),
        W::GlobalGet(linker.object_constant(kind, name).index),
    ]);
}

fn chrono_field<R: Read + Seek>(name: &str, linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    constant(Builtin::ChronoField, name, linker, code);
}

fn unit<R: Read + Seek>(name: &str, linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    constant(Builtin::ChronoUnit, name, linker, code);
}

fn factory<R: Read + Seek>(
    op: Operation,
    weekday: Option<u32>,
    ordinal: Option<i32>,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.push(W::I32Const(op as i32));
    if let Some(weekday) = weekday {
        if op == Operation::InMonth {
            code.extend([W::LocalGet(weekday), W::RefIsNull, W::If(BlockType::Empty)]);
            exceptions::throw_new_with_message(
                linker.exception(Builtin::NullPointerException),
                W::Call(super::super::concat::word("dayOfWeek", linker)),
                code,
            );
            code.push(W::End);
        }
        code.extend([
            W::LocalGet(weekday),
            W::Call(virtual_call(DOW, "getValue", "()I", linker)?),
        ]);
    } else {
        code.push(W::I32Const(0));
    }
    if let Some(ordinal) = ordinal {
        code.push(W::I32Const(ordinal));
    } else if op == Operation::InMonth {
        code.push(W::LocalGet(0)); // Explicit ordinal is the first argument.
    } else {
        code.push(W::I32Const(0));
    }
    code.push(W::RefNull(crate::wasm::bytecode::link::NULL_REF));
    code.push(W::StructNew(linker.builtin_instance(TemporalAdjusterValue)));
    Ok(())
}

fn get_weekday<R: Read + Seek>(
    receiver: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.push(W::LocalGet(receiver));
    chrono_field("DAY_OF_WEEK", linker, code);
    code.push(W::Call(virtual_call(
        ACCESSOR,
        "get",
        "(Ljava/time/temporal/TemporalField;)I",
        linker,
    )?));
    Ok(())
}

fn end<R: Read + Seek>(
    field: &str,
    receiver: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.push(W::LocalGet(receiver));
    chrono_field(field, linker, code);
    code.extend([
        W::Call(virtual_call(ACCESSOR, "range", FIELD_RANGE, linker)?),
        W::Call(virtual_call(
            Builtin::ValueRange,
            "getMaximum",
            "()J",
            linker,
        )?),
    ]);
    Ok(())
}

fn with_day<R: Read + Seek>(
    day: &str,
    last: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.push(W::LocalGet(1));
    chrono_field(day, linker, code);
    if last {
        end(day, 1, linker, code)?;
    } else {
        code.push(W::I64Const(1));
    }
    code.push(W::Call(virtual_call(TEMPORAL, "with", WITH, linker)?));
    Ok(())
}

fn period<R: Read + Seek>(
    operation: Operation,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    use Operation::*;
    let year = matches!(operation, FirstYear | LastYear | NextYear);
    let last = matches!(operation, LastMonth | LastYear);
    with_day(
        if year { "DAY_OF_YEAR" } else { "DAY_OF_MONTH" },
        last,
        linker,
        code,
    )?;
    if matches!(operation, NextMonth | NextYear) {
        code.push(W::I64Const(1));
        unit(if year { "YEARS" } else { "MONTHS" }, linker, code);
        code.push(W::Call(virtual_call(TEMPORAL, "plus", PLUS, linker)?));
    }
    Ok(())
}

fn in_month<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let (ordinal, base, difference) = (2, 3, 4);
    field(class, 2, 0, code);
    code.extend([
        W::LocalTee(ordinal),
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Result(PAYLOAD)),
    ]);
    with_day("DAY_OF_MONTH", true, linker, code)?;
    code.push(W::Else);
    with_day("DAY_OF_MONTH", false, linker, code)?;
    code.push(W::End);
    code.push(W::LocalSet(base));
    field(class, 1, 0, code);
    get_weekday(base, linker, code)?;
    code.extend([
        W::I32Sub,
        W::LocalSet(difference),
        W::LocalGet(base),
        W::LocalGet(ordinal),
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Result(ValType::I32)),
        // Normalize the difference towards the beginning of the month.
        W::LocalGet(difference),
        W::I32Const(7),
        W::I32Sub,
        W::I32Const(7),
        W::I32RemS,
        W::LocalGet(ordinal),
        W::I32Const(1),
        W::I32Add,
        W::I32Const(7),
        W::I32Mul,
        W::I32Add,
        W::Else,
        W::LocalGet(difference),
        W::I32Const(7),
        W::I32Add,
        W::I32Const(7),
        W::I32RemS,
        W::LocalGet(ordinal),
        W::I32Const(1),
        W::I32Sub,
        W::I32Const(7),
        W::I32Mul,
        W::I32Add,
        W::End,
        W::I64ExtendI32S,
    ]);
    unit("DAYS", linker, code);
    code.push(W::Call(virtual_call(TEMPORAL, "plus", PLUS, linker)?));
    Ok(())
}

fn relative<R: Read + Seek>(
    operation: Operation,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let previous = matches!(operation, Operation::Previous | Operation::PreviousOrSame);
    let (current, distance) = (2, 4);
    get_weekday(1, linker, code)?;
    code.push(W::LocalSet(current));
    if previous {
        code.push(W::LocalGet(current));
        field(class, 1, 0, code);
    } else {
        field(class, 1, 0, code);
        code.push(W::LocalGet(current));
    }
    code.extend([W::I32Sub, W::LocalSet(distance)]);
    if matches!(operation, Operation::NextOrSame | Operation::PreviousOrSame) {
        code.extend([
            W::LocalGet(distance),
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::LocalGet(1),
            W::Return,
            W::End,
        ]);
    }
    code.extend([
        W::LocalGet(1),
        W::LocalGet(distance),
        W::LocalGet(distance),
        W::I32Const(7),
        W::I32Add,
        W::LocalGet(distance),
        W::I32Const(0),
        W::I32GtS,
        W::Select,
        W::I64ExtendI32S,
    ]);
    unit("DAYS", linker, code);
    code.push(W::Call(virtual_call(
        TEMPORAL,
        if previous { "minus" } else { "plus" },
        PLUS,
        linker,
    )?));
    Ok(())
}

fn adjust<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    use ValType::I32;
    nonnull(1, linker, code);
    // A date operator changes only the date of the original Temporal.
    field(class, 3, 0, code);
    code.extend([
        W::LocalTee(3),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(1),
        W::LocalGet(3),
        W::LocalGet(1),
        W::Call(static_call(
            class,
            DATE,
            "from",
            "(Ljava/time/temporal/TemporalAccessor;)Ljava/time/LocalDate;",
            linker,
        )?),
        W::Call(virtual_call(
            Builtin::Sam(crate::wasm::bytecode::sam::UNARY_OPERATOR),
            "apply",
            "(Ljava/lang/Object;)Ljava/lang/Object;",
            linker,
        )?),
    ]);
    let date = linker.classes.load_builtin(DATE);
    linker.checked_cast(date, 3, code);
    code.extend([
        W::Call(virtual_call(TEMPORAL, "with", TEMPORAL_WITH, linker)?),
        W::Return,
        W::End,
    ]);
    for operation in PERIOD_OPERATIONS
        .into_iter()
        .chain(RELATIVE_OPERATIONS)
        .chain([Operation::InMonth])
    {
        field(class, 0, 0, code);
        code.extend([
            W::I32Const(operation as i32),
            W::I32Eq,
            W::If(BlockType::Empty),
        ]);
        if PERIOD_OPERATIONS.contains(&operation) {
            period(operation, linker, code)?;
        } else if operation == Operation::InMonth {
            in_month(class, linker, code)?;
        } else {
            relative(operation, class, linker, code)?;
        }
        code.extend([W::Return, W::End]);
    }
    code.push(W::Unreachable);
    Ok(vec![I32, PAYLOAD, I32])
}

fn weekday_from<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    code.extend([
        W::LocalGet(0),
        W::RefTestNonNull(HeapType::Concrete(class)),
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::Return,
        W::End,
    ]);
    let date_error = linker.exception(Builtin::DateTimeException);
    exceptions::open_catch(code);
    get_weekday(0, linker, code)?;
    code.extend([
        W::Call(static_call(
            class,
            DOW,
            "of",
            "(I)Ljava/time/DayOfWeek;",
            linker,
        )?),
        W::Return,
    ]);
    exceptions::close_catch(code);
    code.extend([
        W::LocalTee(1),
        W::RefTestNonNull(HeapType::Concrete(date_error)),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(1),
        W::Throw(TAG),
        W::End,
    ]);
    word(
        "Unable to obtain DayOfWeek from TemporalAccessor: ",
        linker,
        code,
    );
    object_string(0, linker, code)?;
    word(" of type ", linker, code);
    code.extend([
        W::LocalGet(0),
        W::Call(virtual_call(
            Builtin::Object,
            "getClass",
            "()Ljava/lang/Class;",
            linker,
        )?),
        W::Call(virtual_call(
            Builtin::Class,
            "getName",
            "()Ljava/lang/String;",
            linker,
        )?),
        W::Call(linker.concatenate_strings(4)),
        W::LocalSet(2),
    ]);
    code.extend(exceptions::new_throwable(
        date_error,
        W::LocalGet(1),
        W::LocalGet(2),
        true,
    ));
    code.push(W::Throw(TAG));
    Ok(vec![PAYLOAD, PAYLOAD])
}

fn apply_partial<R: Read + Seek>(
    builtin: Builtin,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    use crate::wasm::bytecode::zoned_date_time;
    let chronology = zoned_date_time::Class::Chronology.builtin();
    code.extend([
        W::LocalGet(1),
        W::Call(static_call(
            class,
            chronology,
            "from",
            "(Ljava/time/temporal/TemporalAccessor;)Ljava/time/chrono/Chronology;",
            linker,
        )?),
    ]);
    zoned_date_time::iso(linker, code);
    code.extend([W::RefEq, W::I32Eqz, W::If(BlockType::Empty)]);
    exceptions::throw_new_with_message(
        linker.exception(Builtin::DateTimeException),
        W::Call(super::super::concat::word(
            "Adjustment only supported on ISO date-time",
            linker,
        )),
        code,
    );
    code.extend([W::End, W::LocalGet(1)]);
    let component = match builtin {
        YEAR => "YEAR",
        YEAR_MONTH => "PROLEPTIC_MONTH",
        MONTH | MONTH_DAY => "MONTH_OF_YEAR",
        _ => unreachable!(),
    };
    let with = virtual_call(TEMPORAL, "with", WITH, linker)?;
    let read = virtual_call(builtin, "getLong", super::GET_LONG, linker)?;
    chrono_field(component, linker, code);
    code.push(W::LocalGet(0));
    chrono_field(component, linker, code);
    code.extend([W::Call(read), W::Call(with)]);
    if builtin != MONTH_DAY {
        return Ok(Vec::new());
    }
    // The adjusted receiver supplies the last valid day for its new month.
    code.push(W::LocalSet(1));
    end("DAY_OF_MONTH", 1, linker, code)?;
    code.extend([W::LocalSet(2), W::LocalGet(1)]);
    chrono_field("DAY_OF_MONTH", linker, code);
    code.push(W::LocalGet(0));
    chrono_field("DAY_OF_MONTH", linker, code);
    code.extend([
        W::Call(read),
        W::LocalTee(3),
        W::LocalGet(2),
        W::LocalGet(3),
        W::LocalGet(2),
        W::I64LtS,
        W::Select,
        W::Call(with),
    ]);
    Ok(vec![ValType::I64; 2])
}

fn apply_this<R: Read + Seek>(
    builtin: Builtin,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let with = virtual_call(TEMPORAL, "with", WITH, linker)?;
    code.push(W::LocalGet(1));
    if builtin != LocalTime {
        chrono_field("EPOCH_DAY", linker, code);
        if matches!(builtin, CHRONO_DATE | ChronoLocalDateTime) {
            code.push(W::LocalGet(0));
            if builtin == ChronoLocalDateTime {
                code.push(W::Call(virtual_call(
                    builtin,
                    "toLocalDate",
                    "()Ljava/time/chrono/ChronoLocalDate;",
                    linker,
                )?));
            }
            code.push(W::Call(virtual_call(
                CHRONO_DATE,
                "toEpochDay",
                "()J",
                linker,
            )?));
        } else if builtin == DATE {
            field(class, 0, 0, code);
        } else {
            field(class, 0, 0, code);
            code.push(W::Call(virtual_call(DATE, "toEpochDay", "()J", linker)?));
        }
        code.push(W::Call(with));
    }
    if !matches!(builtin, DATE | CHRONO_DATE) {
        chrono_field("NANO_OF_DAY", linker, code);
        if builtin == LocalTime {
            field(class, 0, 0, code);
        } else {
            if builtin == ChronoLocalDateTime {
                code.extend([
                    W::LocalGet(0),
                    W::Call(virtual_call(
                        builtin,
                        "toLocalTime",
                        "()Ljava/time/LocalTime;",
                        linker,
                    )?),
                ]);
            } else {
                field(class, 1, 0, code);
            }
            code.push(W::Call(virtual_call(
                LocalTime,
                "toNanoOfDay",
                "()J",
                linker,
            )?));
        }
        code.push(W::Call(with));
    }
    Ok(())
}

pub(in crate::wasm::bytecode) fn emit<R: Read + Seek>(
    builtin: Builtin,
    method: Method,
    linker: &mut Linker<R>,
) -> Result<Body> {
    let class = linker.classes.load_builtin(builtin);
    let mut code = Vec::new();
    let locals = match method {
        Method::DateOperator => {
            code.extend([W::LocalGet(0), W::RefIsNull, W::If(BlockType::Empty)]);
            exceptions::throw_new_with_message(
                linker.exception(Builtin::NullPointerException),
                W::Call(super::super::concat::word("dateBasedAdjuster", linker)),
                &mut code,
            );
            code.extend([
                W::End,
                W::I32Const(0),
                W::I32Const(0),
                W::I32Const(0),
                W::LocalGet(0),
                W::StructNew(linker.builtin_instance(TemporalAdjusterValue)),
            ]);
            Vec::new()
        }
        Method::Factory(op, day, ordinal) => {
            factory(op, day, ordinal, linker, &mut code)?;
            Vec::new()
        }
        Method::Adjust => adjust(class, linker, &mut code)?,
        Method::WeekdayFrom => weekday_from(class, linker, &mut code)?,
        Method::ApplyThis if matches!(builtin, YEAR | YEAR_MONTH | MONTH | MONTH_DAY) => {
            apply_partial(builtin, class, linker, &mut code)?
        }
        Method::ApplyThis => {
            apply_this(builtin, class, linker, &mut code)?;
            Vec::new()
        }
        Method::With(_) => {
            nonnull(1, linker, &mut code);
            code.extend([
                W::LocalGet(1),
                W::LocalGet(0),
                W::Call(virtual_call(ADJUSTER, "adjustInto", APPLY, linker)?),
            ]);
            if builtin == TEMPORAL {
                Vec::new()
            } else if builtin == ChronoLocalDateTime {
                crate::wasm::bytecode::zoned_date_time::validate_local_adjustment(2, linker, &mut code)?;
                vec![PAYLOAD]
            } else {
                linker.checked_cast(class, 2, &mut code);
                vec![PAYLOAD]
            }
        }
    };
    code.push(W::End);
    Ok(Body::new(locals, code))
}
