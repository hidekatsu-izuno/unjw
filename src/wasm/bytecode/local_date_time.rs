//! LocalDateTime composed of the runtime's LocalDate and LocalTime values.

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, HeapType, Instruction as W, ValType};

use crate::{
    java::classfile::{ABSTRACT, BRIDGE, PUBLIC, STATIC, SYNTHETIC},
    wasm::archive_runtime::{local_date as date_abi, zoned_date_time as abi},
};

use super::{
    Body,
    documents::{field, nonnull, virtual_call},
    exceptions::{Builtin, PAYLOAD},
    instant,
    link::Linker,
    local_date,
    local_time::{self as clock, DAY, NANO, Unit},
    zoned_date_time,
};

use Builtin::{ChronoLocalDateTime, LocalDateTime, LocalTime};
use clock::TIME;
type Class = Builtin;
const DATE: Builtin = Builtin::LocalDate(local_date::Class::Date);
const OFFSET: Builtin = Builtin::ZonedDateTime(zoned_date_time::Class::ZoneOffset);
const LOCAL_DATE: &str = "()Ljava/time/LocalDate;";
const CHRONO_DATE: &str = "()Ljava/time/chrono/ChronoLocalDate;";
const COMPOSE: &str = "(Ljava/time/LocalDate;Ljava/time/LocalTime;)Ljava/time/LocalDateTime;";
const DATE_TIME: &str = "()Ljava/time/LocalDateTime;";
const CHANGE: &str = "(J)Ljava/time/LocalDateTime;";
const ADJUST: &str = "(I)Ljava/time/LocalDateTime;";
const CHRONO_COMPARE: &str = "(Ljava/time/chrono/ChronoLocalDateTime;)I";
const CHRONO_TEST: &str = "(Ljava/time/chrono/ChronoLocalDateTime;)Z";
const EPOCH: &str = "(Ljava/time/ZoneOffset;)J";
const INSTANT: &str = "(Ljava/time/ZoneOffset;)Ljava/time/Instant;";
const DATE_SLOT: u32 = 0;
const TIME_SLOT: u32 = 1;
pub(super) const FIELDS: &[ValType] = &[PAYLOAD; 2];
pub(super) const CONSTANTS: &[&str] = &["MIN", "MAX"];

pub(super) fn compose<R: Read + Seek>(linker: &mut Linker<R>) -> Result<u32> {
    instant::static_call(0, LocalDateTime, "of", COMPOSE, linker)
}

pub(super) fn emit_constant<R: Read + Seek>(
    class: u32,
    name: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let (day, time) = match name {
        "MIN" => (date_abi::MIN_DAY, 0),
        "MAX" => (date_abi::MAX_DAY, DAY - 1),
        _ => unreachable!("LocalDateTime constant"),
    };
    code.extend([
        W::I64Const(day),
        W::StructNew(linker.builtin_instance(DATE)),
        W::I64Const(time),
        W::StructNew(linker.builtin_instance(LocalTime)),
        W::StructNew(class),
    ]);
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Relation {
    Compare,
    Bridge,
    Before,
    After,
    Equal,
}

#[derive(Clone, Copy)]
pub(super) enum Method {
    Now(bool),
    ClockNow,
    Query(bool),
    Format,
    Compose,
    Components(bool, u32),
    OfInstant,
    OfEpoch,
    AtZone(bool),
    AtOffset,
    Timeline,
    From,
    ChronoFrom,
    Date(bool),
    Time,
    ReadDate(&'static str, &'static str),
    ReadTime(&'static str),
    ShiftDate(&'static str),
    ShiftTime(Unit, bool),
    WithDate(&'static str),
    WithTime(&'static str),
    Truncate,
    Epoch(bool),
    Parse,
    ParseFormatted,
    Text,
    Compare(Relation),
    Equals,
    Hash,
    DateChronology,
    Abstract,
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (LocalDateTime, "now", "(Ljava/time/Clock;)Ljava/time/LocalDateTime;") => Self::ClockNow,
        (LocalDateTime | ChronoLocalDateTime, "query", "(Ljava/time/temporal/TemporalQuery;)Ljava/lang/Object;") => Self::Query(class == ChronoLocalDateTime),
        (LocalDateTime | ChronoLocalDateTime, "format", "(Ljava/time/format/DateTimeFormatter;)Ljava/lang/String;") => Self::Format,
        (LocalDateTime, "now", DATE_TIME | "(Ljava/time/ZoneId;)Ljava/time/LocalDateTime;") => Self::Now(descriptor != DATE_TIME),
        (LocalDateTime, "of", COMPOSE) => Self::Compose,
        (LocalDateTime, "of", "(IIIII)Ljava/time/LocalDateTime;") => Self::Components(false, 2),
        (LocalDateTime, "of", "(IIIIII)Ljava/time/LocalDateTime;") => Self::Components(false, 3),
        (LocalDateTime, "of", "(IIIIIII)Ljava/time/LocalDateTime;") => Self::Components(false, 4),
        (LocalDateTime, "of", "(ILjava/time/Month;III)Ljava/time/LocalDateTime;") => Self::Components(true, 2),
        (LocalDateTime, "of", "(ILjava/time/Month;IIII)Ljava/time/LocalDateTime;") => Self::Components(true, 3),
        (LocalDateTime, "of", "(ILjava/time/Month;IIIII)Ljava/time/LocalDateTime;") => Self::Components(true, 4),
        (LocalDateTime, "ofInstant", "(Ljava/time/Instant;Ljava/time/ZoneId;)Ljava/time/LocalDateTime;") => Self::OfInstant,
        (LocalDateTime, "ofEpochSecond", "(JILjava/time/ZoneOffset;)Ljava/time/LocalDateTime;") => Self::OfEpoch,
        (LocalDateTime, "atOffset", "(Ljava/time/ZoneOffset;)Ljava/time/OffsetDateTime;") => Self::AtOffset,
        (LocalDateTime, "atZone", "(Ljava/time/ZoneId;)Ljava/time/ZonedDateTime;" | "(Ljava/time/ZoneId;)Ljava/time/chrono/ChronoZonedDateTime;") =>
            Self::AtZone(descriptor.ends_with("/ChronoZonedDateTime;")),
        (ChronoLocalDateTime, "atZone", "(Ljava/time/ZoneId;)Ljava/time/chrono/ChronoZonedDateTime;") => Self::Abstract,
        (ChronoLocalDateTime, "timeLineOrder","()Ljava/util/Comparator;") => Self::Timeline,
        (ChronoLocalDateTime, "from", "(Ljava/time/temporal/TemporalAccessor;)Ljava/time/chrono/ChronoLocalDateTime;") => Self::ChronoFrom,
        (LocalDateTime, "from", "(Ljava/time/temporal/TemporalAccessor;)Ljava/time/LocalDateTime;") => Self::From,
        (LocalDateTime, "parse", "(Ljava/lang/CharSequence;Ljava/time/format/DateTimeFormatter;)Ljava/time/LocalDateTime;") => Self::ParseFormatted,
        (LocalDateTime, "parse", "(Ljava/lang/CharSequence;)Ljava/time/LocalDateTime;") => Self::Parse,
        (LocalDateTime, "toString", "()Ljava/lang/String;") => Self::Text,
        (LocalDateTime, "toLocalDate", LOCAL_DATE | CHRONO_DATE) => Self::Date(descriptor == CHRONO_DATE),
        (LocalDateTime, "toLocalTime", TIME) => Self::Time,
        (ChronoLocalDateTime, "getChronology", "()Ljava/time/chrono/Chronology;") => Self::DateChronology,
        (ChronoLocalDateTime, "toLocalDate", CHRONO_DATE) => Self::Abstract,
        (ChronoLocalDateTime, "equals", "(Ljava/lang/Object;)Z") => Self::Abstract,
        (ChronoLocalDateTime, "hashCode", "()I") => Self::Abstract,
        (ChronoLocalDateTime, "toString", "()Ljava/lang/String;") => Self::Abstract,
        (ChronoLocalDateTime, "toLocalTime", TIME) => Self::Abstract,
        (LocalDateTime, "getYear", "()I") => Self::ReadDate("getYear", "()I"),
        (LocalDateTime, "getMonthValue", "()I") => Self::ReadDate("getMonthValue", "()I"),
        (LocalDateTime, "getDayOfMonth", "()I") => Self::ReadDate("getDayOfMonth", "()I"),
        (LocalDateTime, "getDayOfYear", "()I") => Self::ReadDate("getDayOfYear", "()I"),
        (LocalDateTime, "getMonth", "()Ljava/time/Month;") => Self::ReadDate("getMonth", "()Ljava/time/Month;"),
        (LocalDateTime, "getDayOfWeek", "()Ljava/time/DayOfWeek;") => Self::ReadDate("getDayOfWeek", "()Ljava/time/DayOfWeek;"),
        (LocalDateTime, "getHour", "()I") => Self::ReadTime("getHour"),
        (LocalDateTime, "getMinute", "()I") => Self::ReadTime("getMinute"),
        (LocalDateTime, "getSecond", "()I") => Self::ReadTime("getSecond"),
        (LocalDateTime, "getNano", "()I") => Self::ReadTime("getNano"),
        (LocalDateTime, "plusYears", CHANGE) => Self::ShiftDate("plusYears"),
        (LocalDateTime, "plusMonths", CHANGE) => Self::ShiftDate("plusMonths"),
        (LocalDateTime, "plusWeeks", CHANGE) => Self::ShiftDate("plusWeeks"),
        (LocalDateTime, "plusDays", CHANGE) => Self::ShiftDate("plusDays"),
        (LocalDateTime, "minusYears", CHANGE) => Self::ShiftDate("minusYears"),
        (LocalDateTime, "minusMonths", CHANGE) => Self::ShiftDate("minusMonths"),
        (LocalDateTime, "minusWeeks", CHANGE) => Self::ShiftDate("minusWeeks"),
        (LocalDateTime, "minusDays", CHANGE) => Self::ShiftDate("minusDays"),
        (LocalDateTime, "plusHours" | "minusHours", CHANGE) => Self::ShiftTime(Unit::Hours, name == "minusHours"),
        (LocalDateTime, "plusMinutes" | "minusMinutes", CHANGE) => Self::ShiftTime(Unit::Minutes, name == "minusMinutes"),
        (LocalDateTime, "plusSeconds" | "minusSeconds", CHANGE) => Self::ShiftTime(Unit::Seconds, name == "minusSeconds"),
        (LocalDateTime, "plusNanos" | "minusNanos", CHANGE) => Self::ShiftTime(Unit::Nanos, name == "minusNanos"),
        (LocalDateTime, "withYear", ADJUST) => Self::WithDate("withYear"),
        (LocalDateTime, "withMonth", ADJUST) => Self::WithDate("withMonth"),
        (LocalDateTime, "withDayOfMonth", ADJUST) => Self::WithDate("withDayOfMonth"),
        (LocalDateTime, "withDayOfYear", ADJUST) => Self::WithDate("withDayOfYear"),
        (LocalDateTime, "truncatedTo", "(Ljava/time/temporal/TemporalUnit;)Ljava/time/LocalDateTime;") => Self::Truncate,
        (LocalDateTime, "withHour", ADJUST) => Self::WithTime("withHour"),
        (LocalDateTime, "withMinute", ADJUST) => Self::WithTime("withMinute"),
        (LocalDateTime, "withSecond", ADJUST) => Self::WithTime("withSecond"),
        (LocalDateTime, "withNano", ADJUST) => Self::WithTime("withNano"),
        (LocalDateTime | ChronoLocalDateTime, "compareTo", CHRONO_COMPARE) => Self::Compare(Relation::Compare),
        (LocalDateTime | ChronoLocalDateTime, "compareTo", "(Ljava/lang/Object;)I") => Self::Compare(Relation::Bridge),
        (LocalDateTime | ChronoLocalDateTime, "isBefore", CHRONO_TEST) => Self::Compare(Relation::Before),
        (LocalDateTime | ChronoLocalDateTime, "isAfter", CHRONO_TEST) => Self::Compare(Relation::After),
        (LocalDateTime | ChronoLocalDateTime, "isEqual", CHRONO_TEST) => Self::Compare(Relation::Equal),
        (ChronoLocalDateTime, "toEpochSecond", EPOCH) => Self::Epoch(false),
        (ChronoLocalDateTime, "toInstant", INSTANT) => Self::Epoch(true),
        (LocalDateTime, "equals", "(Ljava/lang/Object;)Z") => Self::Equals,
        (LocalDateTime, "hashCode", "()I") => Self::Hash,
    }

    pub fn access(self) -> u16 {
        PUBLIC
            | match self {
                Self::Now(_)
                | Self::ClockNow
                | Self::Compose
                | Self::Components(_, _)
                | Self::OfInstant
                | Self::OfEpoch
                | Self::ChronoFrom
                | Self::Timeline
                | Self::From
                | Self::ParseFormatted
                | Self::Parse => STATIC,
                Self::Date(true) | Self::AtZone(true) | Self::Compare(Relation::Bridge) => {
                    BRIDGE | SYNTHETIC
                }
                Self::Abstract => ABSTRACT,
                _ => 0,
            }
    }

    pub fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        let mut locals = Vec::new();
        if matches!(
            self,
            Self::Now(_)
                | Self::ClockNow
                | Self::Compose
                | Self::Components(_, _)
                | Self::OfInstant
                | Self::OfEpoch
                | Self::ShiftDate(_)
                | Self::ShiftTime(_, _)
                | Self::WithDate(_)
                | Self::Truncate
                | Self::WithTime(_)
                | Self::Parse
        ) {
            linker.builtin_instance(LocalDateTime);
        }
        match self {
            Self::ClockNow => {
                clock::clock_parts(linker, &mut code)?;
                locals.extend([PAYLOAD; 2]);
                locals.extend(clock::INSTANT_LOCALS);
                from_parts(class, 3, 4, linker, &mut code)?;
            }
            Self::Format => clock::format_with(linker, &mut code)?,
            Self::Query(true) => zoned_date_time::chrono_local_query(true, linker, &mut code)?,
            Self::Query(false) => zoned_date_time::default_query(linker, &mut code)?,
            Self::Now(zone) => {
                let first = u32::from(zone);
                clock::instant_parts(None, zone.then_some(0), first, linker, &mut code)?;
                locals.extend(clock::INSTANT_LOCALS);
                from_parts(class, first, first + 1, linker, &mut code)?;
            }
            Self::Compose => {
                clock::require(0, "date", linker, &mut code);
                clock::require(1, "time", linker, &mut code);
                code.extend([W::LocalGet(0), W::LocalGet(1), W::StructNew(class)]);
            }
            Self::Components(month, count) => {
                let date = instant::static_call(
                    0,
                    DATE,
                    "of",
                    if month {
                        "(ILjava/time/Month;I)Ljava/time/LocalDate;"
                    } else {
                        "(III)Ljava/time/LocalDate;"
                    },
                    linker,
                )?;
                let time = instant::static_call(
                    0,
                    LocalTime,
                    "of",
                    match count {
                        2 => "(II)Ljava/time/LocalTime;",
                        3 => "(III)Ljava/time/LocalTime;",
                        _ => "(IIII)Ljava/time/LocalTime;",
                    },
                    linker,
                )?;
                code.extend([
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::LocalGet(2),
                    W::Call(date),
                ]);
                code.extend((3..3 + count).map(W::LocalGet));
                code.extend([W::Call(time), W::StructNew(class)]);
            }
            Self::OfInstant => {
                clock::instant_parts(Some(0), Some(1), 2, linker, &mut code)?;
                locals.extend(clock::INSTANT_LOCALS);
                from_parts(class, 2, 3, linker, &mut code)?;
            }
            Self::OfEpoch => {
                clock::require(2, "offset", linker, &mut code);
                clock::validate(1, false, "NanoOfSecond", NANO - 1, 3, linker, &mut code)?;
                code.extend([
                    W::LocalGet(0),
                    W::LocalGet(2),
                    W::Call(virtual_call(OFFSET, "getTotalSeconds", "()I", linker)?),
                    W::I64ExtendI32S,
                    W::I64Add,
                    W::LocalSet(0),
                ]);
                from_parts(class, 0, 1, linker, &mut code)?;
                locals.push(PAYLOAD);
            }
            Self::ChronoFrom => {
                zoned_date_time::chrono_from(ChronoLocalDateTime, linker, &mut code)?;
                locals.push(PAYLOAD);
            }
            Self::Timeline => super::zoned_date_time::ordering::factory(
                super::zoned_date_time::Class::StampOrder,
                linker,
                &mut code,
            ),
            Self::From => {
                clock::from_temporal(LocalDateTime, linker, &mut code)?;
                locals.extend([PAYLOAD; 2]);
            }
            Self::Date(_) => field(class, DATE_SLOT, 0, &mut code),
            Self::Time => field(class, TIME_SLOT, 0, &mut code),
            Self::AtOffset => {
                let of = instant::static_call(
                    class,
                    zoned_date_time::Class::OffsetDateTime.builtin(),
                    "of",
                    "(Ljava/time/LocalDateTime;Ljava/time/ZoneOffset;)Ljava/time/OffsetDateTime;",
                    linker,
                )?;
                code.extend([W::LocalGet(0), W::LocalGet(1), W::Call(of)]);
            }
            Self::AtZone(_) => {
                let resolve = instant::static_call(
                    class,
                    zoned_date_time::Class::Zoned.builtin(),
                    "of",
                    "(Ljava/time/LocalDateTime;Ljava/time/ZoneId;)Ljava/time/ZonedDateTime;",
                    linker,
                )?;
                code.extend([W::LocalGet(0), W::LocalGet(1), W::Call(resolve)]);
            }
            Self::ReadDate(method, descriptor) => {
                field(class, DATE_SLOT, 0, &mut code);
                code.push(W::Call(virtual_call(DATE, method, descriptor, linker)?));
            }
            Self::ReadTime(method) => {
                field(class, TIME_SLOT, 0, &mut code);
                code.push(W::Call(virtual_call(LocalTime, method, "()I", linker)?));
            }
            Self::ShiftDate(method) | Self::WithDate(method) => {
                let descriptor = if matches!(self, Self::ShiftDate(_)) {
                    "(J)Ljava/time/LocalDate;"
                } else {
                    "(I)Ljava/time/LocalDate;"
                };
                field(class, DATE_SLOT, 0, &mut code);
                code.extend([
                    W::LocalGet(1),
                    W::Call(virtual_call(DATE, method, descriptor, linker)?),
                ]);
                replace_part(class, DATE_SLOT, 2, &mut code);
                locals.push(PAYLOAD);
            }
            Self::Truncate => {
                field(class, TIME_SLOT, 0, &mut code);
                code.extend([
                    W::LocalGet(1),
                    W::Call(virtual_call(
                        LocalTime,
                        "truncatedTo",
                        "(Ljava/time/temporal/TemporalUnit;)Ljava/time/LocalTime;",
                        linker,
                    )?),
                ]);
                replace_part(class, TIME_SLOT, 1, &mut code);
            }
            Self::WithTime(method) => {
                field(class, TIME_SLOT, 0, &mut code);
                code.extend([
                    W::LocalGet(1),
                    W::Call(virtual_call(
                        LocalTime,
                        method,
                        "(I)Ljava/time/LocalTime;",
                        linker,
                    )?),
                ]);
                replace_part(class, TIME_SLOT, 2, &mut code);
                locals.push(PAYLOAD);
            }
            Self::ShiftTime(unit, minus) => {
                shift_time(class, unit, minus, linker, &mut code)?;
                locals.push(ValType::I64);
            }
            Self::ParseFormatted => {
                locals = super::zoned_date_time::parse_formatted(
                    Builtin::LocalDateTime,
                    class,
                    linker,
                    &mut code,
                )?
            }
            Self::Parse => {
                clock::parse_parts(abi::LOCAL_DATE_TIME_PARSE, linker, &mut locals, &mut code)?;
                from_parts(
                    class,
                    clock::PARSED_SECONDS,
                    clock::PARSED_NANOS,
                    linker,
                    &mut code,
                )?;
            }
            Self::Text => {
                field(class, TIME_SLOT, 0, &mut code);
                code.extend([
                    W::Call(virtual_call(LocalTime, "toNanoOfDay", "()J", linker)?),
                    W::LocalSet(1),
                ]);
                let mut seconds = Vec::new();
                field(class, DATE_SLOT, 0, &mut seconds);
                seconds.extend([
                    W::Call(virtual_call(DATE, "toEpochDay", "()J", linker)?),
                    W::I64Const(abi::DAY_SECONDS),
                    W::I64Mul,
                    W::LocalGet(1),
                    W::I64Const(NANO),
                    W::I64DivU,
                    W::I64Add,
                ]);
                clock::format_parts(
                    abi::LOCAL_DATE_TIME_TEXT,
                    seconds,
                    [W::LocalGet(1), W::I64Const(NANO), W::I64RemU, W::I32WrapI64],
                    linker,
                    &mut code,
                )?;
                locals.push(ValType::I64);
            }
            Self::Epoch(instant) => epoch(instant, linker, &mut code)?,
            Self::Compare(relation) => {
                comparison(relation, linker, &mut code)?;
                locals.push(ValType::I32);
            }
            Self::Equals => {
                code.extend([
                    W::LocalGet(1),
                    W::RefTestNonNull(HeapType::Concrete(class)),
                    W::If(BlockType::Result(ValType::I32)),
                ]);
                for (slot, owner) in [(DATE_SLOT, DATE), (TIME_SLOT, LocalTime)] {
                    field(class, slot, 0, &mut code);
                    field(class, slot, 1, &mut code);
                    code.push(W::Call(virtual_call(
                        owner,
                        "equals",
                        "(Ljava/lang/Object;)Z",
                        linker,
                    )?));
                }
                code.extend([W::I32And, W::Else, W::I32Const(0), W::End]);
            }
            Self::Hash => {
                for (slot, owner) in [(DATE_SLOT, DATE), (TIME_SLOT, LocalTime)] {
                    field(class, slot, 0, &mut code);
                    code.push(W::Call(virtual_call(owner, "hashCode", "()I", linker)?));
                }
                code.push(W::I32Xor);
            }
            Self::DateChronology => {
                zoned_date_time::date_chronology(ChronoLocalDateTime, linker, &mut code)?
            }
            Self::Abstract => code.push(W::Unreachable),
        }
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}

// LocalDateTime.with(date, time) returns this if both references are
// unchanged. The component operation has already validated the input.
fn replace_part(class: u32, slot: u32, result: u32, code: &mut Vec<W<'static>>) {
    code.push(W::LocalTee(result));
    field(class, slot, 0, code);
    code.extend([
        W::RefEq,
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::Return,
        W::End,
    ]);
    for part in [DATE_SLOT, TIME_SLOT] {
        if part == slot {
            code.push(W::LocalGet(result));
        } else {
            field(class, part, 0, code);
        }
    }
    code.push(W::StructNew(class));
}

fn from_parts<R: Read + Seek>(
    class: u32,
    seconds: u32,
    nanos: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let date = instant::static_call(0, DATE, "ofEpochDay", "(J)Ljava/time/LocalDate;", linker)?;
    clock::floor_div(seconds, abi::DAY_SECONDS, code);
    code.push(W::Call(date));
    clock::time_from_parts(clock::of_nanos(linker)?, seconds, nanos, code);
    code.push(W::StructNew(class));
    Ok(())
}

fn shift_time<R: Read + Seek>(
    class: u32,
    unit: Unit,
    minus: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let to_nanos = virtual_call(LocalTime, "toNanoOfDay", "()J", linker)?;
    code.extend([
        W::LocalGet(1),
        W::I64Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::Return,
        W::End,
    ]);
    field(class, TIME_SLOT, 0, code);
    code.push(W::Call(to_nanos));
    clock::shift_remainder(1, unit, minus, code);
    code.extend([W::I64Add, W::LocalSet(2)]);
    field(class, DATE_SLOT, 0, code);
    if minus {
        code.push(W::I64Const(0));
    }
    code.extend([W::LocalGet(1), W::I64Const(DAY / unit.nanos()), W::I64DivS]);
    if minus {
        code.push(W::I64Sub);
    }
    clock::floor_div(2, DAY, code);
    code.extend([
        W::I64Add,
        W::Call(virtual_call(
            DATE,
            "plusDays",
            "(J)Ljava/time/LocalDate;",
            linker,
        )?),
    ]);
    // A whole number of days leaves the original LocalTime intact.
    clock::floor_mod(2, DAY, code);
    code.push(W::LocalTee(2));
    field(class, TIME_SLOT, 0, code);
    code.extend([W::Call(to_nanos), W::I64Eq, W::If(BlockType::Result(PAYLOAD))]);
    field(class, TIME_SLOT, 0, code);
    code.extend([
        W::Else,
        W::LocalGet(2),
        W::Call(clock::of_nanos(linker)?),
        W::End,
        W::StructNew(class),
    ]);
    Ok(())
}

fn epoch<R: Read + Seek>(
    as_instant: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    clock::require(1, "offset", linker, code);
    let date = virtual_call(ChronoLocalDateTime, "toLocalDate", CHRONO_DATE, linker)?;
    let time = virtual_call(ChronoLocalDateTime, "toLocalTime", clock::TIME, linker)?;
    let day = virtual_call(
        local_date::Class::Chrono.builtin(),
        "toEpochDay",
        "()J",
        linker,
    )?;
    let seconds = virtual_call(LocalTime, "toSecondOfDay", "()I", linker)?;
    let offset = virtual_call(OFFSET, "getTotalSeconds", "()I", linker)?;
    code.extend([
        W::LocalGet(0),
        W::Call(date),
        W::Call(day),
        W::I64Const(abi::DAY_SECONDS),
        W::I64Mul,
        W::LocalGet(0),
        W::Call(time),
        W::Call(seconds),
        W::I64ExtendI32U,
        W::I64Add,
        W::LocalGet(1),
        W::Call(offset),
        W::I64ExtendI32S,
        W::I64Sub,
    ]);
    if as_instant {
        let nanos = virtual_call(LocalTime, "getNano", "()I", linker)?;
        let of = instant::static_call(
            0,
            Builtin::Instant,
            "ofEpochSecond",
            "(JJ)Ljava/time/Instant;",
            linker,
        )?;
        code.extend([
            W::LocalGet(0),
            W::Call(time),
            W::Call(nanos),
            W::I64ExtendI32U,
            W::Call(of),
        ]);
    }
    Ok(())
}

fn comparison<R: Read + Seek>(
    relation: Relation,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    nonnull(1, linker, code);
    if matches!(relation, Relation::Bridge) {
        let chrono = linker.classes.load_builtin(ChronoLocalDateTime);
        code.push(W::LocalGet(1));
        linker.checked_cast(chrono, 1, code);
        code.push(W::Drop);
    }
    if matches!(relation, Relation::Compare | Relation::Bridge) {
        let date = virtual_call(ChronoLocalDateTime, "toLocalDate", CHRONO_DATE, linker)?;
        let time = virtual_call(ChronoLocalDateTime, "toLocalTime", clock::TIME, linker)?;
        let date_order = virtual_call(
            local_date::Class::Chrono.builtin(),
            "compareTo",
            "(Ljava/time/chrono/ChronoLocalDate;)I",
            linker,
        )?;
        let time_order = virtual_call(LocalTime, "compareTo", "(Ljava/time/LocalTime;)I", linker)?;
        code.extend([
            W::LocalGet(0),
            W::Call(date),
            W::LocalGet(1),
            W::Call(date),
            W::Call(date_order),
            W::LocalTee(2),
            W::I32Eqz,
            W::If(BlockType::Result(ValType::I32)),
            W::LocalGet(0),
            W::Call(time),
            W::LocalGet(1),
            W::Call(time),
            W::Call(time_order),
            W::Else,
            W::LocalGet(2),
            W::End,
        ]);
        return zoned_date_time::ordering::break_tie(ChronoLocalDateTime, linker, code);
    }
    zoned_date_time::ordering::timeline(true, 0, linker, code)?;
    match relation {
        Relation::Before => code.extend([W::I32Const(0), W::I32LtS]),
        Relation::After => code.extend([W::I32Const(0), W::I32GtS]),
        Relation::Equal => code.push(W::I32Eqz),
        Relation::Compare | Relation::Bridge => {}
    }
    Ok(())
}
