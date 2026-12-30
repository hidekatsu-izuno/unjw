//! LocalTime as an immutable nanosecond-of-day value.

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, HeapType, Instruction as W, ValType};

use crate::{
    java::classfile::{BRIDGE, PUBLIC, STATIC, SYNTHETIC},
    wasm::archive_runtime::{Import, zoned_date_time as abi},
};

use super::{
    Body,
    arrays::ARRAY_HEAP,
    concat::word,
    documents::{field, nonnull, virtual_call},
    exceptions::{self, Builtin, PAYLOAD},
    instant,
    link::{Linker, NULL_REF},
    temporal, zoned_date_time,
};

pub(super) const NANO: i64 = 1_000_000_000;
pub(super) const DAY: i64 = abi::DAY_SECONDS * NANO;
pub(super) const FIELDS: &[ValType] = &[ValType::I64];
pub(super) const CONSTANTS: &[&str] = &["MIN", "MIDNIGHT", "NOON", "MAX"];
pub(super) const TIME: &str = "()Ljava/time/LocalTime;";
const CHANGE: &str = "(J)Ljava/time/LocalTime;";
const ADJUST: &str = "(I)Ljava/time/LocalTime;";
const ZONE: Builtin = Builtin::ZonedDateTime(zoned_date_time::Class::ZoneId);

use Builtin::LocalTime;
type Class = Builtin;

pub(super) fn emit_constant(class: u32, name: &str, code: &mut Vec<W<'static>>) {
    let nanos = match name {
        "MIN" | "MIDNIGHT" => 0,
        "NOON" => DAY / 2,
        "MAX" => DAY - 1,
        _ => unreachable!("LocalTime constant"),
    };
    code.extend([W::I64Const(nanos), W::StructNew(class)]);
}

pub(super) fn of_nanos<R: Read + Seek>(linker: &mut Linker<R>) -> Result<u32> {
    instant::static_call(0, LocalTime, "ofNanoOfDay", CHANGE, linker)
}

// LocalTime.ofNanoOfDay is the shared construction path for validated clock
// arithmetic. Cache the 24 whole hours, including the public MIN and NOON.
fn of_day<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    use W::*;
    const HOUR: i64 = 3600 * NANO;
    let array = linker.classes.load("[Ljava/time/LocalTime;")?;
    let hours = linker.builtin_global("java/time/LocalTime/HOURS", super::Value::Ref(array));
    code.extend([
        LocalGet(0), I64Const(HOUR), I64RemU, I64Eqz, If(BlockType::Empty),
        GlobalGet(hours), RefIsNull, If(BlockType::Empty),
        Call(linker.initialize(class)),
    ]);
    for hour in 0..24 {
        match hour {
            0 => code.push(GlobalGet(linker.object_constant(LocalTime, "MIN").index)),
            12 => code.push(GlobalGet(linker.object_constant(LocalTime, "NOON").index)),
            _ => code.extend([I64Const(hour * HOUR), StructNew(class)]),
        }
    }
    code.extend([
        ArrayNewFixed { array_type_index: array, array_size: 24 },
        GlobalSet(hours), End,
        GlobalGet(hours), RefCastNonNull(HeapType::Concrete(array)),
        LocalGet(0), I64Const(HOUR), I64DivU, I32WrapI64, ArrayGet(array), Return,
        End, LocalGet(0), StructNew(class),
    ]);
    Ok(())
}

fn changed<R: Read + Seek>(
    class: u32,
    result: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.push(W::LocalTee(result));
    field(class, 0, 0, code);
    code.extend([
        W::I64Eq, W::If(BlockType::Empty), W::LocalGet(0), W::Return, W::End,
        W::LocalGet(result), W::Call(of_nanos(linker)?),
    ]);
    Ok(())
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Unit {
    Hours,
    Minutes,
    Seconds,
    Nanos,
}

impl Unit {
    pub(super) fn nanos(self) -> i64 {
        match self {
            Self::Hours => 3600 * NANO,
            Self::Minutes => 60 * NANO,
            Self::Seconds => NANO,
            Self::Nanos => 1,
        }
    }

    fn modulus(self) -> i64 {
        match self {
            Self::Hours => 24,
            Self::Minutes | Self::Seconds => 60,
            Self::Nanos => NANO,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Hours => "HourOfDay",
            Self::Minutes => "MinuteOfHour",
            Self::Seconds => "SecondOfMinute",
            Self::Nanos => "NanoOfSecond",
        }
    }

    fn extract(self, code: &mut Vec<W<'static>>) {
        if self.nanos() > 1 {
            code.extend([W::I64Const(self.nanos()), W::I64DivU]);
        }
        if !matches!(self, Self::Hours) {
            code.extend([W::I64Const(self.modulus()), W::I64RemU]);
        }
    }
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Relation {
    Compare,
    Bridge,
    Before,
    After,
}

#[derive(Clone, Copy)]
pub(super) enum Method {
    Now(bool),
    ClockNow,
    Query,
    Format,
    Of(u32),
    OfDay(bool),
    OfInstant,
    EpochSecond,
    Get(Unit),
    Nanos,
    Seconds,
    Shift(Unit, bool),
    With(Unit),
    Truncate,
    AtDate,
    AtOffset,
    From,
    Parse,
    ParseFormatted,
    String,
    Comparison(Relation),
    Equal,
    Hash,
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (LocalTime, "now", "(Ljava/time/Clock;)Ljava/time/LocalTime;") => Self::ClockNow,
        (LocalTime, "query", "(Ljava/time/temporal/TemporalQuery;)Ljava/lang/Object;") => Self::Query,
        (LocalTime, "format", "(Ljava/time/format/DateTimeFormatter;)Ljava/lang/String;") => Self::Format,
        (LocalTime, "now", TIME | "(Ljava/time/ZoneId;)Ljava/time/LocalTime;") => Self::Now(descriptor != TIME),
        (LocalTime, "of", "(II)Ljava/time/LocalTime;") => Self::Of(2),
        (LocalTime, "of", "(III)Ljava/time/LocalTime;") => Self::Of(3),
        (LocalTime, "of", "(IIII)Ljava/time/LocalTime;") => Self::Of(4),
        (LocalTime, "ofSecondOfDay", CHANGE) => Self::OfDay(false),
        (LocalTime, "ofNanoOfDay", CHANGE) => Self::OfDay(true),
        (LocalTime, "toEpochSecond", "(Ljava/time/LocalDate;Ljava/time/ZoneOffset;)J") => Self::EpochSecond,
        (LocalTime, "ofInstant", "(Ljava/time/Instant;Ljava/time/ZoneId;)Ljava/time/LocalTime;") => Self::OfInstant,
        (LocalTime, "getHour", "()I") => Self::Get(Unit::Hours),
        (LocalTime, "getMinute", "()I") => Self::Get(Unit::Minutes),
        (LocalTime, "getSecond", "()I") => Self::Get(Unit::Seconds),
        (LocalTime, "getNano", "()I") => Self::Get(Unit::Nanos),
        (LocalTime, "toNanoOfDay", "()J") => Self::Nanos,
        (LocalTime, "toSecondOfDay", "()I") => Self::Seconds,
        (LocalTime, "plusHours" | "minusHours", CHANGE) => Self::Shift(Unit::Hours, name == "minusHours"),
        (LocalTime, "plusMinutes" | "minusMinutes", CHANGE) => Self::Shift(Unit::Minutes, name == "minusMinutes"),
        (LocalTime, "plusSeconds" | "minusSeconds", CHANGE) => Self::Shift(Unit::Seconds, name == "minusSeconds"),
        (LocalTime, "plusNanos" | "minusNanos", CHANGE) => Self::Shift(Unit::Nanos, name == "minusNanos"),
        (LocalTime, "truncatedTo", "(Ljava/time/temporal/TemporalUnit;)Ljava/time/LocalTime;") => Self::Truncate,
        (LocalTime, "withHour", ADJUST) => Self::With(Unit::Hours),
        (LocalTime, "withMinute", ADJUST) => Self::With(Unit::Minutes),
        (LocalTime, "withSecond", ADJUST) => Self::With(Unit::Seconds),
        (LocalTime, "withNano", ADJUST) => Self::With(Unit::Nanos),
        (LocalTime, "atDate", "(Ljava/time/LocalDate;)Ljava/time/LocalDateTime;") => Self::AtDate,
        (LocalTime, "atOffset", "(Ljava/time/ZoneOffset;)Ljava/time/OffsetTime;") => Self::AtOffset,
        (LocalTime, "from", "(Ljava/time/temporal/TemporalAccessor;)Ljava/time/LocalTime;") => Self::From,
        (LocalTime, "parse", "(Ljava/lang/CharSequence;Ljava/time/format/DateTimeFormatter;)Ljava/time/LocalTime;") => Self::ParseFormatted,
        (LocalTime, "parse", "(Ljava/lang/CharSequence;)Ljava/time/LocalTime;") => Self::Parse,
        (LocalTime, "toString", "()Ljava/lang/String;") => Self::String,
        (LocalTime, "compareTo", "(Ljava/time/LocalTime;)I") => Self::Comparison(Relation::Compare),
        (LocalTime, "compareTo", "(Ljava/lang/Object;)I") => Self::Comparison(Relation::Bridge),
        (LocalTime, "isBefore", "(Ljava/time/LocalTime;)Z") => Self::Comparison(Relation::Before),
        (LocalTime, "isAfter", "(Ljava/time/LocalTime;)Z") => Self::Comparison(Relation::After),
        (LocalTime, "equals", "(Ljava/lang/Object;)Z") => Self::Equal,
        (LocalTime, "hashCode", "()I") => Self::Hash,
    }

    pub fn since(self) -> u16 {
        if matches!(self, Self::OfInstant | Self::EpochSecond) {
            9
        } else {
            8
        }
    }

    pub fn access(self) -> u16 {
        PUBLIC
            | match self {
                Self::Now(_)
                | Self::ClockNow
                | Self::Of(_)
                | Self::OfDay(_)
                | Self::OfInstant
                | Self::ParseFormatted
                | Self::Parse
                | Self::From => STATIC,
                Self::Comparison(Relation::Bridge) => BRIDGE | SYNTHETIC,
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
                | Self::Of(_)
                | Self::OfDay(_)
                | Self::OfInstant
                | Self::Shift(_, _)
                | Self::With(_)
                | Self::Parse
        ) {
            linker.builtin_instance(LocalTime);
        }
        match self {
            Self::ClockNow => {
                clock_parts(linker, &mut code)?;
                locals.extend([PAYLOAD; 2]);
                locals.extend(INSTANT_LOCALS);
                time_from_parts(of_nanos(linker)?, 3, 4, &mut code);
            }
            Self::Format => format_with(linker, &mut code)?,
            Self::Query => zoned_date_time::default_query(linker, &mut code)?,
            Self::Now(zone) => {
                let first = u32::from(zone);
                instant_parts(None, zone.then_some(0), first, linker, &mut code)?;
                locals.extend(INSTANT_LOCALS);
                time_from_parts(of_nanos(linker)?, first, first + 1, &mut code);
            }
            Self::EpochSecond => {
                require(1, "date", linker, &mut code);
                epoch_second(1, 0, 2, linker, &mut code)?;
            }
            Self::OfInstant => {
                instant_parts(Some(0), Some(1), 2, linker, &mut code)?;
                locals.extend(INSTANT_LOCALS);
                time_from_parts(of_nanos(linker)?, 2, 3, &mut code);
            }
            Self::Of(count) => {
                let units = [Unit::Hours, Unit::Minutes, Unit::Seconds, Unit::Nanos];
                for (index, unit) in (0..count).zip(units) {
                    validate(
                        index,
                        false,
                        unit.name(),
                        unit.modulus() - 1,
                        count,
                        linker,
                        &mut code,
                    )?;
                }
                for (index, unit) in (0..count).zip(units) {
                    code.extend([
                        W::LocalGet(index),
                        W::I64ExtendI32S,
                        W::I64Const(unit.nanos()),
                        W::I64Mul,
                    ]);
                    if index != 0 {
                        code.push(W::I64Add);
                    }
                }
                code.push(W::Call(of_nanos(linker)?));
                locals.push(PAYLOAD);
            }
            Self::Truncate => {
                instant::unit_nonnull(1, "getDuration()", linker, &mut code);
                let nanos = linker.object_constant(Builtin::ChronoUnit, "NANOS");
                code.extend([
                    W::Call(linker.initialize(nanos.owner)),
                    W::GlobalGet(nanos.index),
                    W::LocalGet(1),
                    W::RefEq,
                    W::If(BlockType::Empty),
                    W::LocalGet(0),
                    W::Return,
                    W::End,
                ]);
                instant::truncation_unit(linker, &mut code)?;
                field(class, 0, 0, &mut code);
                code.extend([
                    W::LocalGet(2),
                    W::I64DivS,
                    W::LocalGet(2),
                    W::I64Mul,
                    W::Call(of_nanos(linker)?),
                ]);
                locals.push(ValType::I64);
                linker.builtin_instance(LocalTime);
            }
            Self::OfDay(nanos) => {
                let (label, maximum, unit) = if nanos {
                    ("NanoOfDay", DAY - 1, 1)
                } else {
                    ("SecondOfDay", abi::DAY_SECONDS - 1, NANO)
                };
                validate(0, true, label, maximum, 1, linker, &mut code)?;
                if nanos {
                    of_day(class, linker, &mut code)?;
                } else {
                    code.extend([
                        W::LocalGet(0), W::I64Const(unit), W::I64Mul,
                        W::Call(of_nanos(linker)?),
                    ]);
                }
                locals.push(PAYLOAD);
            }
            Self::Get(unit) => {
                field(class, 0, 0, &mut code);
                unit.extract(&mut code);
                code.push(W::I32WrapI64);
            }
            Self::Nanos => field(class, 0, 0, &mut code),
            Self::Seconds => {
                field(class, 0, 0, &mut code);
                code.extend([W::I64Const(NANO), W::I64DivU, W::I32WrapI64]);
            }
            Self::Shift(unit, minus) => {
                field(class, 0, 0, &mut code);
                shift_remainder(1, unit, minus, &mut code);
                code.extend([W::I64Add, W::LocalSet(2)]);
                floor_mod(2, DAY, &mut code);
                changed(class, 2, linker, &mut code)?;
                locals.push(ValType::I64);
            }
            Self::With(unit) => {
                validate(
                    1,
                    false,
                    unit.name(),
                    unit.modulus() - 1,
                    2,
                    linker,
                    &mut code,
                )?;
                field(class, 0, 0, &mut code);
                code.extend([W::LocalGet(1), W::I64ExtendI32S]);
                field(class, 0, 0, &mut code);
                unit.extract(&mut code);
                code.extend([
                    W::I64Sub,
                    W::I64Const(unit.nanos()),
                    W::I64Mul,
                    W::I64Add,
                ]);
                changed(class, 3, linker, &mut code)?;
                locals.extend([PAYLOAD, ValType::I64]);
            }
            Self::AtDate => {
                let method = super::local_date_time::compose(linker)?;
                code.extend([W::LocalGet(1), W::LocalGet(0), W::Call(method)]);
            }
            Self::AtOffset => {
                let method = instant::static_call(
                    class,
                    zoned_date_time::Class::OffsetTime.builtin(),
                    "of",
                    "(Ljava/time/LocalTime;Ljava/time/ZoneOffset;)Ljava/time/OffsetTime;",
                    linker,
                )?;
                code.extend([W::LocalGet(0), W::LocalGet(1), W::Call(method)]);
            }
            Self::From => {
                from_temporal(LocalTime, linker, &mut code)?;
                locals.push(PAYLOAD);
            }
            Self::ParseFormatted => {
                locals = super::zoned_date_time::parse_formatted(
                    Builtin::LocalTime,
                    class,
                    linker,
                    &mut code,
                )?
            }
            Self::Parse => {
                parse_parts(abi::ISO_TIME, linker, &mut locals, &mut code)?;
                time_from_parts(of_nanos(linker)?, PARSED_SECONDS, PARSED_NANOS, &mut code);
            }
            Self::String => {
                field(class, 0, 0, &mut code);
                code.push(W::LocalSet(1));
                format_parts(
                    abi::LOCAL_TIME_TEXT,
                    [W::LocalGet(1), W::I64Const(NANO), W::I64DivU],
                    [W::LocalGet(1), W::I64Const(NANO), W::I64RemU, W::I32WrapI64],
                    linker,
                    &mut code,
                )?;
                locals.push(ValType::I64);
            }
            Self::Comparison(relation) => {
                nonnull(1, linker, &mut code);
                if matches!(relation, Relation::Bridge) {
                    code.push(W::LocalGet(1));
                    linker.checked_cast(class, 1, &mut code);
                    code.push(W::Drop);
                }
                let mut operands = Vec::new();
                field(class, 0, 0, &mut operands);
                field(class, 0, 1, &mut operands);
                compare(relation, &operands, &mut code);
            }
            Self::Equal => {
                code.extend([
                    W::LocalGet(1),
                    W::RefTestNonNull(HeapType::Concrete(class)),
                    W::If(BlockType::Result(ValType::I32)),
                ]);
                field(class, 0, 0, &mut code);
                field(class, 0, 1, &mut code);
                code.extend([W::I64Eq, W::Else, W::I32Const(0), W::End]);
            }
            Self::Hash => {
                field(class, 0, 0, &mut code);
                field(class, 0, 0, &mut code);
                code.extend([W::I64Const(32), W::I64ShrU, W::I64Xor, W::I32WrapI64]);
            }
        }
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}

pub(super) fn compare(relation: Relation, values: &[W<'static>], code: &mut Vec<W<'static>>) {
    code.extend(values.iter().cloned());
    match relation {
        Relation::Before => code.push(W::I64LtS),
        Relation::After => code.push(W::I64GtS),
        Relation::Compare | Relation::Bridge => {
            code.push(W::I64GtS);
            code.extend(values.iter().cloned());
            code.extend([W::I64LtS, W::I32Sub]);
        }
    }
}

pub(super) fn validate<R: Read + Seek>(
    argument: u32,
    long: bool,
    label: &str,
    maximum: i64,
    message: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.push(W::LocalGet(argument));
    if !long {
        code.push(W::I64ExtendI32S);
    }
    code.extend([W::I64Const(maximum), W::I64GtU, W::If(BlockType::Empty)]);
    let convert = instant::static_call(
        0,
        Builtin::String,
        "valueOf",
        if long {
            "(J)Ljava/lang/String;"
        } else {
            "(I)Ljava/lang/String;"
        },
        linker,
    )?;
    let concat = linker.concatenate_strings(2);
    let prefix = word(
        &format!("Invalid value for {label} (valid values 0 - {maximum}): "),
        linker,
    );
    code.extend([
        W::Call(prefix),
        W::LocalGet(argument),
        W::Call(convert),
        W::Call(concat),
        W::LocalSet(message),
    ]);
    exceptions::throw_new_with_message(
        linker.exception(Builtin::DateTimeException),
        W::LocalGet(message),
        code,
    );
    code.push(W::End);
    Ok(())
}

pub(super) fn require<R: Read + Seek>(
    local: u32,
    label: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.extend([W::LocalGet(local), W::RefIsNull, W::If(BlockType::Empty)]);
    let message = word(label, linker);
    exceptions::throw_new_with_message(
        linker.exception(Builtin::NullPointerException),
        W::Call(message),
        code,
    );
    code.push(W::End);
}

pub(super) fn shift_remainder(argument: u32, unit: Unit, minus: bool, code: &mut Vec<W<'static>>) {
    if minus {
        code.push(W::I64Const(0));
    }
    let nanos = unit.nanos();
    code.extend([
        W::LocalGet(argument),
        W::I64Const(DAY / nanos),
        W::I64RemS,
        W::I64Const(nanos),
        W::I64Mul,
    ]);
    if minus {
        code.push(W::I64Sub);
    }
}

pub(super) fn floor_mod(local: u32, divisor: i64, code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalGet(local),
        W::I64Const(divisor),
        W::I64RemS,
        W::LocalTee(local),
        W::I64Const(0),
        W::I64LtS,
        W::If(BlockType::Result(ValType::I64)),
        W::LocalGet(local),
        W::I64Const(divisor),
        W::I64Add,
        W::Else,
        W::LocalGet(local),
        W::End,
    ]);
}

pub(super) fn floor_div(local: u32, divisor: i64, code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalGet(local),
        W::I64Const(divisor),
        W::I64DivS,
        W::LocalGet(local),
        W::I64Const(divisor),
        W::I64RemS,
        W::I64Const(0),
        W::I64LtS,
        W::I64ExtendI32U,
        W::I64Sub,
    ]);
}

pub(super) fn time_from_parts(factory: u32, seconds: u32, nanos: u32, code: &mut Vec<W<'static>>) {
    floor_mod(seconds, abi::DAY_SECONDS, code);
    code.extend([
        W::I64Const(NANO),
        W::I64Mul,
        W::LocalGet(nanos),
        W::I64ExtendI32U,
        W::I64Add,
        W::Call(factory),
    ]);
}

pub(super) const INSTANT_LOCALS: [ValType; 3] = [ValType::I64, ValType::I32, PAYLOAD];

// Both overloads check their date/time argument before checking the offset.
// Compute directly from the immutable payloads without allocating a LocalDateTime.
pub(super) fn epoch_second<R: Read + Seek>(
    date: u32,
    time: u32,
    offset: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    require(offset, "offset", linker, code);
    let date_class = linker
        .classes
        .load_builtin(super::local_date::Class::Date.builtin());
    let time_class = linker.classes.load_builtin(LocalTime);
    let seconds = virtual_call(
        zoned_date_time::Class::ZoneOffset.builtin(),
        "getTotalSeconds",
        "()I",
        linker,
    )?;
    field(date_class, 0, date, code);
    code.extend([W::I64Const(abi::DAY_SECONDS), W::I64Mul]);
    field(time_class, 0, time, code);
    code.extend([
        W::I64Const(NANO),
        W::I64DivU,
        W::I64Add,
        W::LocalGet(offset),
        W::Call(seconds),
        W::I64ExtendI32S,
        W::I64Sub,
    ]);
    Ok(())
}

pub(super) fn format_with<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    require(1, "formatter", linker, code);
    let format = virtual_call(
        zoned_date_time::Class::Formatter.builtin(),
        "format",
        "(Ljava/time/temporal/TemporalAccessor;)Ljava/lang/String;",
        linker,
    )?;
    code.extend([W::LocalGet(1), W::LocalGet(0), W::Call(format)]);
    Ok(())
}

// Read a user-supplied clock once, in the order specified by the JDK.
// Use the same conversion on Java 8, where LocalTime.ofInstant is not public.
pub(super) fn clock_parts<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    require(0, "clock", linker, code);
    let clock = zoned_date_time::Class::Clock.builtin();
    let instant = virtual_call(clock, "instant", "()Ljava/time/Instant;", linker)?;
    let zone = virtual_call(clock, "getZone", "()Ljava/time/ZoneId;", linker)?;
    code.extend([
        W::LocalGet(0),
        W::Call(instant),
        W::LocalSet(1),
        W::LocalGet(0),
        W::Call(zone),
        W::LocalSet(2),
    ]);
    instant_parts(Some(1), Some(2), 3, linker, code)
}

pub(super) fn instant_parts<R: Read + Seek>(
    source: Option<u32>,
    zone: Option<u32>,
    seconds: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    if let Some(source) = source {
        require(source, "instant", linker, code);
    }
    if let Some(zone) = zone {
        require(zone, "zone", linker, code);
    }
    let nanos = seconds + 1;
    let instant = seconds + 2;
    if let Some(source) = source {
        code.push(W::LocalGet(source));
    } else {
        code.push(W::Call(instant::static_call(
            0,
            Builtin::Instant,
            "now",
            "()Ljava/time/Instant;",
            linker,
        )?));
    }
    code.push(W::LocalSet(instant));
    let object = linker.classes.load_builtin(Builtin::Instant);
    field(object, instant::NANOS, instant, code);
    code.push(W::LocalSet(nanos));
    field(object, instant::SECONDS, instant, code);
    code.push(W::LocalTee(seconds));
    if let Some(zone) = zone {
        code.extend([
            W::LocalGet(zone),
            W::Call(virtual_call(ZONE, "getId", "()Ljava/lang/String;", linker)?),
            W::LocalSet(instant),
        ]);
        field(linker.runtime_string(), 0, instant, code);
        code.extend([
            W::RefCastNonNull(ARRAY_HEAP),
            W::LocalGet(seconds),
            W::Call(linker.import(Import::ZonedOffsetAt)),
        ]);
    } else {
        code.extend([
            W::LocalGet(seconds),
            W::Call(linker.import(Import::LocalZoneOffset)),
        ]);
    }
    code.extend([W::I64ExtendI32S, W::I64Add, W::LocalSet(seconds)]);
    Ok(())
}

pub(super) const PARSED_SECONDS: u32 = 2;
pub(super) const PARSED_NANOS: u32 = 3;

pub(super) fn parse_parts<R: Read + Seek>(
    mode: i32,
    linker: &mut Linker<R>,
    locals: &mut Vec<ValType>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let (text, index, message, cause) = (1, 4, 5, 6);
    locals.extend([
        PAYLOAD,
        ValType::I64,
        ValType::I32,
        ValType::I32,
        PAYLOAD,
        PAYLOAD,
    ]);
    require(0, "text", linker, code);
    temporal::string_from_sequence(0, linker, code)?;
    code.push(W::LocalSet(text));
    let string = linker.runtime_string();
    field(string, 0, text, code);
    code.extend([
        W::RefCastNonNull(ARRAY_HEAP),
        W::I32Const(mode),
        W::I32Const(i32::from(linker.classes.target_release())),
        W::Call(linker.import(Import::ZonedParse)),
        W::LocalSet(cause),
        W::LocalSet(message),
        W::Drop,
        W::LocalSet(index),
        W::Drop,
        W::LocalSet(PARSED_NANOS),
        W::LocalSet(PARSED_SECONDS),
        W::LocalGet(index),
        W::I32Const(0),
        W::I32GeS,
        W::If(BlockType::Empty),
        W::LocalGet(message),
        W::StructNew(string),
        W::LocalSet(message),
        W::LocalGet(cause),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(cause),
        W::StructNew(string),
        W::LocalSet(cause),
    ]);
    code.extend(exceptions::new_throwable(
        linker.exception(Builtin::DateTimeException),
        W::RefNull(NULL_REF),
        W::LocalGet(cause),
        false,
    ));
    code.extend([W::LocalSet(cause), W::End]);
    temporal::throw_parse_error(
        linker.exception(Builtin::DateTimeParseException),
        W::LocalGet(message),
        W::LocalGet(text),
        W::LocalGet(index),
        W::LocalGet(cause),
        code,
    );
    code.push(W::End);
    Ok(())
}

pub(super) fn format_parts<R: Read + Seek>(
    mode: i32,
    seconds: impl IntoIterator<Item = W<'static>>,
    nanos: impl IntoIterator<Item = W<'static>>,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let chars = linker.classes.load("[C")?;
    code.extend([W::I32Const(0), W::ArrayNewDefault(chars), W::I32Const(mode)]);
    code.extend(seconds);
    code.extend(nanos);
    code.extend([
        W::I32Const(0),
        W::RefNull(ARRAY_HEAP),
        W::Call(linker.import(Import::ZonedFormat)),
        W::Drop,
        W::StructNew(linker.runtime_string()),
    ]);
    Ok(())
}

pub(super) fn from_temporal<R: Read + Seek>(
    result: Builtin,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    const ACCESSOR: Builtin = Builtin::Temporal(temporal::Class::Accessor);
    const FACTORY: &str = "()Ljava/time/temporal/TemporalQuery;";
    const QUERY: &str = "(Ljava/time/temporal/TemporalQuery;)Ljava/lang/Object;";
    require(0, "temporal", linker, code);
    let class = linker.classes.load_builtin(result);
    code.extend([
        W::LocalGet(0),
        W::RefTestNonNull(HeapType::Concrete(class)),
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::Return,
        W::End,
    ]);
    if result == Builtin::LocalDateTime {
        return date_time_from_temporal(linker, code);
    }

    let name = match result {
        Builtin::LocalTime => "localTime",
        Builtin::ZonedDateTime(zoned_date_time::Class::ZoneId) => "zone",
        Builtin::ZonedDateTime(zoned_date_time::Class::ZoneOffset) => "offset",
        _ => "localDate",
    };
    let factory = instant::static_call(
        class,
        zoned_date_time::Class::Queries.builtin(),
        name,
        FACTORY,
        linker,
    )?;
    let query = virtual_call(ACCESSOR, "query", QUERY, linker)?;
    code.extend([W::LocalGet(0), W::Call(factory), W::Call(query)]);
    linker.checked_cast(class, 1, code);
    code.extend([
        W::LocalTee(1),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(1),
        W::Return,
        W::End,
    ]);
    from_failure(result, W::RefNull(NULL_REF), linker, code)
}

fn date_time_from_temporal<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    const TIME: &str = "(Ljava/time/temporal/TemporalAccessor;)Ljava/time/LocalTime;";
    const DATE: &str = "(Ljava/time/temporal/TemporalAccessor;)Ljava/time/LocalDate;";
    let result = Builtin::LocalDateTime;
    let date = super::local_date::Class::Date.builtin();
    for source in [
        zoned_date_time::Class::Zoned,
        zoned_date_time::Class::OffsetDateTime,
    ] {
        let source = source.builtin();
        let getter = virtual_call(
            source,
            "toLocalDateTime",
            "()Ljava/time/LocalDateTime;",
            linker,
        )?;
        code.extend([
            W::LocalGet(0),
            W::RefTestNonNull(HeapType::Concrete(linker.classes.load_builtin(source))),
            W::If(BlockType::Empty),
            W::LocalGet(0),
            W::Call(getter),
            W::Return,
            W::End,
        ]);
    }

    let class = linker.classes.load_builtin(result);
    let from_date = instant::static_call(class, date, "from", DATE, linker)?;
    let from_time = instant::static_call(class, Builtin::LocalTime, "from", TIME, linker)?;
    let compose = super::local_date_time::compose(linker)?;
    exceptions::open_catch(code);
    code.extend([
        W::LocalGet(0),
        W::Call(from_date),
        W::LocalGet(0),
        W::Call(from_time),
        W::Call(compose),
        W::Return,
    ]);
    close_from_catch(result, linker, code)
}

// The failed conversion no longer needs the first two reference locals.
// Keep the original DateTimeException as the cause and propagate other throws.
pub(super) fn close_from_catch<R: Read + Seek>(
    result: Builtin,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    exceptions::close_catch(code);
    let exception = linker.exception(Builtin::DateTimeException);
    code.extend([
        W::LocalTee(2),
        W::RefTestNonNull(HeapType::Concrete(exception)),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(2),
        W::Throw(exceptions::TAG),
        W::End,
    ]);
    from_failure(result, W::LocalGet(2), linker, code)
}

fn from_failure<R: Read + Seek>(
    result: Builtin,
    cause: W<'static>,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let prefix = word(
        &format!(
            "Unable to obtain {} from TemporalAccessor: ",
            result.name().rsplit('/').next().unwrap()
        ),
        linker,
    );
    let delimiter = word(" of type ", linker);
    let text = virtual_call(Builtin::Object, "toString", "()Ljava/lang/String;", linker)?;
    let class = virtual_call(Builtin::Object, "getClass", "()Ljava/lang/Class;", linker)?;
    let get_name = virtual_call(Builtin::Class, "getName", "()Ljava/lang/String;", linker)?;
    let concat = linker.concatenate_strings(4);
    code.extend([
        W::Call(prefix),
        W::LocalGet(0),
        W::Call(text),
        W::Call(delimiter),
        W::LocalGet(0),
        W::Call(class),
        W::Call(get_name),
        W::Call(concat),
    ]);
    let error = linker.exception(Builtin::DateTimeException);
    code.push(W::LocalSet(1));
    code.extend(exceptions::new_throwable(
        error,
        cause,
        W::LocalGet(1),
        true,
    ));
    code.push(W::Throw(exceptions::TAG));
    Ok(())
}
