//! Values with a fixed offset, including conversions used by JDBC drivers.

use super::*;
use crate::wasm::bytecode::{boxing::Primitive, documents::nonnull};

pub(super) const CLOCK_TIME: u32 = 0;
pub(super) const CLOCK_OFFSET: u32 = 1;
const OFFSET_CLASS: Builtin = Builtin::ZonedDateTime(ZoneOffset);
const DATE_CLASS: Builtin = Builtin::LocalDate(local_date::Class::Date);
const DATE_TIME_CLASS: Builtin = Builtin::LocalDateTime;
const TIME_CLASS: Builtin = Builtin::LocalTime;
const OFFSET_DATE: Builtin = Builtin::ZonedDateTime(OffsetDateTime);
const OFFSET_NOW: &str = "()Ljava/time/OffsetDateTime;";
const OFFSET_ZONED_NOW: &str = "(Ljava/time/ZoneId;)Ljava/time/OffsetDateTime;";
const OFFSET_CLOCK_NOW: &str = "(Ljava/time/Clock;)Ljava/time/OffsetDateTime;";
pub(super) const OFFSET_AT_INSTANT: &str =
    "(Ljava/time/Instant;Ljava/time/ZoneId;)Ljava/time/OffsetDateTime;";
const TIME_INSTANT: &str = "(Ljava/time/Instant;Ljava/time/ZoneId;)Ljava/time/OffsetTime;";
const TIME_CLOCK: &str = "(Ljava/time/Clock;)Ljava/time/OffsetTime;";
const OFFSET_TIME: Builtin = Builtin::ZonedDateTime(OffsetTime);
pub(super) const DATE_FACTORY: &str =
    "(Ljava/time/LocalDateTime;Ljava/time/ZoneOffset;)Ljava/time/OffsetDateTime;";
pub(super) const TIME_FACTORY: &str =
    "(Ljava/time/LocalTime;Ljava/time/ZoneOffset;)Ljava/time/OffsetTime;";
const DATE_PARTS: &str = "(Ljava/time/LocalDate;Ljava/time/LocalTime;)Ljava/time/LocalDateTime;";

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Now(u8),
    TimeInstant,
    TimeEpoch,
    Date,
    DateParts(bool),
    Time,
    TimeParts,
    Read(u32),
    ReadDate(&'static str, &'static str),
    ReadTime(&'static str),
    ToTime,
    ToZoned,
    AtZone(bool),
    WithTimeOffset(bool),
    PrefixZone,
    AtDate,
    Equals,
    Hash,
    Text,
    Compare(bool),
    Before,
    After,
    SameInstant,
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (OffsetDateTime, "now", OFFSET_NOW) => Self::Now(0),
        (OffsetDateTime, "now", OFFSET_ZONED_NOW) => Self::Now(1),
        (OffsetDateTime, "now", OFFSET_CLOCK_NOW) => Self::Now(2),
        (OffsetDateTime, "of", DATE_FACTORY) => Self::Date,
        (OffsetDateTime, "of", "(Ljava/time/LocalDate;Ljava/time/LocalTime;Ljava/time/ZoneOffset;)Ljava/time/OffsetDateTime;") => Self::DateParts(false),
        (OffsetDateTime, "of", "(IIIIIIILjava/time/ZoneOffset;)Ljava/time/OffsetDateTime;") => Self::DateParts(true),
        (OffsetTime, "now", "()Ljava/time/OffsetTime;") => Self::Now(0),
        (OffsetTime, "now", "(Ljava/time/ZoneId;)Ljava/time/OffsetTime;") => Self::Now(1),
        (OffsetTime, "now", TIME_CLOCK) => Self::Now(2),
        (OffsetTime, "ofInstant", TIME_INSTANT) => Self::TimeInstant,
        (OffsetTime, "toEpochSecond", "(Ljava/time/LocalDate;)J") => Self::TimeEpoch,
        (OffsetTime, "of", TIME_FACTORY) => Self::Time,
        (OffsetTime, "of", "(IIIILjava/time/ZoneOffset;)Ljava/time/OffsetTime;") => Self::TimeParts,
        (OffsetTime, "toLocalTime", "()Ljava/time/LocalTime;") => Self::Read(CLOCK_TIME),
        (OffsetTime, "getOffset", GET_OFFSET) => Self::Read(CLOCK_OFFSET),
        (OffsetTime, "getHour", "()I") => Self::ReadTime("getHour"),
        (OffsetTime, "getMinute", "()I") => Self::ReadTime("getMinute"),
        (OffsetTime, "getSecond", "()I") => Self::ReadTime("getSecond"),
        (OffsetTime, "getNano", "()I") => Self::ReadTime("getNano"),
        (OffsetTime, "withOffsetSameInstant" | "withOffsetSameLocal", "(Ljava/time/ZoneOffset;)Ljava/time/OffsetTime;") =>
            Self::WithTimeOffset(name == "withOffsetSameInstant"),
        (Zoned | OffsetDateTime, "getMonth", "()Ljava/time/Month;") => Self::ReadDate("getMonth", "()Ljava/time/Month;"),
        (Zoned | OffsetDateTime, "getDayOfWeek", "()Ljava/time/DayOfWeek;") => Self::ReadDate("getDayOfWeek", "()Ljava/time/DayOfWeek;"),
        (OffsetDateTime, "toOffsetTime", "()Ljava/time/OffsetTime;") => Self::ToTime,
        (OffsetDateTime, "toZonedDateTime", "()Ljava/time/ZonedDateTime;") => Self::ToZoned,
        (OffsetDateTime, "atZoneSameInstant" | "atZoneSimilarLocal", "(Ljava/time/ZoneId;)Ljava/time/ZonedDateTime;") =>
            Self::AtZone(name == "atZoneSameInstant"),
        (OffsetTime, "atDate", "(Ljava/time/LocalDate;)Ljava/time/OffsetDateTime;") => Self::AtDate,
        (OffsetTime, "equals", "(Ljava/lang/Object;)Z") => Self::Equals,
        (OffsetTime, "hashCode", "()I") => Self::Hash,
        (OffsetTime, "toString", GET_ID) => Self::Text,
        (OffsetTime | OffsetDateTime, "compareTo", "(Ljava/lang/Object;)I") => Self::Compare(true),
        (OffsetTime, "compareTo", "(Ljava/time/OffsetTime;)I") => Self::Compare(false),
        (OffsetDateTime, "compareTo", "(Ljava/time/OffsetDateTime;)I") => Self::Compare(false),
        (OffsetTime, "isBefore", "(Ljava/time/OffsetTime;)Z") => Self::Before,
        (OffsetDateTime, "isBefore", "(Ljava/time/OffsetDateTime;)Z") => Self::Before,
        (OffsetTime, "isAfter", "(Ljava/time/OffsetTime;)Z") => Self::After,
        (OffsetDateTime, "isAfter", "(Ljava/time/OffsetDateTime;)Z") => Self::After,
        (OffsetTime, "isEqual", "(Ljava/time/OffsetTime;)Z") => Self::SameInstant,
        (OffsetDateTime, "isEqual", "(Ljava/time/OffsetDateTime;)Z") => Self::SameInstant,
        (ZoneId, "ofOffset", "(Ljava/lang/String;Ljava/time/ZoneOffset;)Ljava/time/ZoneId;") => Self::PrefixZone,
    }

    pub(super) fn access(self) -> u16 {
        PUBLIC
            | match self {
                Self::Date
                | Self::Now(_)
                | Self::TimeInstant
                | Self::DateParts(_)
                | Self::Time
                | Self::TimeParts
                | Self::PrefixZone => STATIC,
                Self::Compare(true) => BRIDGE | SYNTHETIC,
                _ => 0,
            }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        match self {
            Self::Now(source) => return now(class, source, linker, code),
            Self::TimeInstant => {
                require_nonnull(0, "instant", linker, code);
                require_nonnull(1, "zone", linker, code);
                let rules = virtual_call(ZoneId.builtin(), "getRules", GET_RULES, linker)?;
                let offset = virtual_call(
                    ZoneRules.builtin(),
                    "getOffset",
                    "(Ljava/time/Instant;)Ljava/time/ZoneOffset;",
                    linker,
                )?;
                let seconds = virtual_call(OFFSET_CLASS, "getTotalSeconds", "()I", linker)?;
                let source = linker.classes.load_builtin(Builtin::Instant);
                field(source, instant::SECONDS, 0, code);
                code.extend([
                    W::LocalGet(1),
                    W::Call(rules),
                    W::LocalGet(0),
                    W::Call(offset),
                    W::LocalTee(1),
                    W::Call(seconds),
                    W::I64ExtendI32S,
                    W::I64Add,
                    W::LocalSet(2),
                ]);
                field(source, instant::NANOS, 0, code);
                code.push(W::LocalSet(3));
                local_time::time_from_parts(local_time::of_nanos(linker)?, 2, 3, code);
                code.extend([
                    W::LocalGet(1),
                    W::StructNew(linker.builtin_instance(OFFSET_TIME)),
                ]);
                return Ok(vec![ValType::I64, ValType::I32]);
            }
            Self::TimeEpoch => {
                nonnull(1, linker, code);
                code.extend([
                    W::LocalGet(1),
                    W::Call(virtual_call(DATE_CLASS, "toEpochDay", "()J", linker)?),
                    W::I64Const(86400),
                    W::I64Mul,
                ]);
                field(class, CLOCK_TIME, 0, code);
                code.extend([
                    W::Call(virtual_call(TIME_CLASS, "toSecondOfDay", "()I", linker)?),
                    W::I64ExtendI32S,
                    W::I64Add,
                ]);
                offset_seconds(class, CLOCK_OFFSET, 0, linker, code);
                code.extend([W::I64ExtendI32S, W::I64Sub]);
            }
            Self::Date => {
                require_nonnull(0, "dateTime", linker, code);
                require_nonnull(1, "offset", linker, code);
                let epoch = virtual_call(
                    DATE_TIME_CLASS,
                    "toEpochSecond",
                    "(Ljava/time/ZoneOffset;)J",
                    linker,
                )?;
                let nano = virtual_call(DATE_TIME_CLASS, "getNano", "()I", linker)?;
                code.extend([
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::Call(epoch),
                    W::LocalGet(0),
                    W::Call(nano),
                    W::LocalGet(1),
                    W::LocalGet(0),
                    W::StructNew(linker.builtin_instance(OFFSET_DATE)),
                ]);
            }
            Self::DateParts(components) => {
                let (count, descriptor) = if components {
                    (7, "(IIIIIII)Ljava/time/LocalDateTime;")
                } else {
                    (2, DATE_PARTS)
                };
                let compose =
                    instant::static_call(class, DATE_TIME_CLASS, "of", descriptor, linker)?;
                let wrap = instant::static_call(class, OFFSET_DATE, "of", DATE_FACTORY, linker)?;
                code.extend((0..count).map(W::LocalGet));
                code.extend([W::Call(compose), W::LocalGet(count), W::Call(wrap)]);
            }
            Self::Time => {
                require_nonnull(0, "time", linker, code);
                require_nonnull(1, "offset", linker, code);
                code.extend([
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::StructNew(linker.builtin_instance(OFFSET_TIME)),
                ]);
            }
            Self::TimeParts => {
                let time = instant::static_call(
                    class,
                    TIME_CLASS,
                    "of",
                    "(IIII)Ljava/time/LocalTime;",
                    linker,
                )?;
                let wrap = instant::static_call(class, OFFSET_TIME, "of", TIME_FACTORY, linker)?;
                code.extend((0..4).map(W::LocalGet));
                code.extend([W::Call(time), W::LocalGet(4), W::Call(wrap)]);
            }
            Self::Read(slot) => field(class, slot, 0, code),
            Self::WithTimeOffset(same_instant) => {
                with_time_offset(same_instant, class, linker, code)?
            }
            Self::PrefixZone => return prefix_zone(class, linker, code),
            Self::AtZone(same_instant) => {
                if same_instant {
                    let to_instant = virtual_call(OFFSET_DATE, "toInstant", TO_INSTANT, linker)?;
                    let at_zone = instant::static_call(
                        class,
                        Zoned.builtin(),
                        "ofInstant",
                        AT_INSTANT,
                        linker,
                    )?;
                    code.extend([
                        W::LocalGet(0),
                        W::Call(to_instant),
                        W::LocalGet(1),
                        W::Call(at_zone),
                    ]);
                } else {
                    let local_date_time = virtual_call(
                        OFFSET_DATE,
                        "toLocalDateTime",
                        "()Ljava/time/LocalDateTime;",
                        linker,
                    )?;
                    let at_zone = instant::static_call(
                        class,
                        Zoned.builtin(),
                        "ofLocal",
                        rules::OF_LOCAL,
                        linker,
                    )?;
                    code.extend([W::LocalGet(0), W::Call(local_date_time), W::LocalGet(1)]);
                    field(class, OFFSET, 0, code);
                    code.push(W::Call(at_zone));
                }
            }
            Self::ReadDate(name, descriptor) => {
                let date = virtual_call(
                    linker.classes.builtin(class).unwrap(),
                    "toLocalDate",
                    "()Ljava/time/LocalDate;",
                    linker,
                )?;
                let accessor = virtual_call(DATE_CLASS, name, descriptor, linker)?;
                code.extend([W::LocalGet(0), W::Call(date), W::Call(accessor)]);
            }
            Self::ReadTime(name) => {
                field(class, CLOCK_TIME, 0, code);
                code.push(W::Call(virtual_call(TIME_CLASS, name, "()I", linker)?));
            }
            Self::ToTime => {
                let time = virtual_call(
                    OFFSET_DATE,
                    "toLocalTime",
                    "()Ljava/time/LocalTime;",
                    linker,
                )?;
                code.extend([W::LocalGet(0), W::Call(time)]);
                field(class, OFFSET, 0, code);
                code.push(W::StructNew(linker.builtin_instance(OFFSET_TIME)));
            }
            Self::ToZoned => {
                let date_time = virtual_call(
                    OFFSET_DATE,
                    "toLocalDateTime",
                    "()Ljava/time/LocalDateTime;",
                    linker,
                )?;
                let zoned = instant::static_call(
                    class,
                    Zoned.builtin(),
                    "of",
                    "(Ljava/time/LocalDateTime;Ljava/time/ZoneId;)Ljava/time/ZonedDateTime;",
                    linker,
                )?;
                code.extend([W::LocalGet(0), W::Call(date_time)]);
                field(class, OFFSET, 0, code);
                code.push(W::Call(zoned));
            }
            Self::AtDate => {
                let combine =
                    instant::static_call(class, DATE_TIME_CLASS, "of", DATE_PARTS, linker)?;
                let wrap = instant::static_call(class, OFFSET_DATE, "of", DATE_FACTORY, linker)?;
                code.push(W::LocalGet(1));
                field(class, CLOCK_TIME, 0, code);
                code.push(W::Call(combine));
                field(class, CLOCK_OFFSET, 0, code);
                code.push(W::Call(wrap));
            }
            Self::Equals => {
                code.extend([
                    W::LocalGet(1),
                    W::RefTestNonNull(HeapType::Concrete(class)),
                    W::If(BlockType::Result(ValType::I32)),
                ]);
                for local in [0, 1] {
                    clock_nanos(class, local, linker, code);
                }
                code.push(W::I64Eq);
                for local in [0, 1] {
                    offset_seconds(class, CLOCK_OFFSET, local, linker, code);
                }
                code.extend([W::I32Eq, W::I32And, W::Else, W::I32Const(0), W::End]);
            }
            Self::Hash => {
                field(class, CLOCK_TIME, 0, code);
                code.push(W::Call(virtual_call(
                    TIME_CLASS, "hashCode", "()I", linker,
                )?));
                offset_seconds(class, CLOCK_OFFSET, 0, linker, code);
                code.push(W::I32Xor);
            }
            Self::Text => {
                field(class, CLOCK_TIME, 0, code);
                code.push(W::Call(virtual_call(
                    TIME_CLASS, "toString", GET_ID, linker,
                )?));
                field(class, CLOCK_OFFSET, 0, code);
                code.push(W::Call(virtual_call(
                    OFFSET_CLASS,
                    "toString",
                    GET_ID,
                    linker,
                )?));
                code.push(W::Call(linker.concatenate_strings(2)));
            }
            Self::Compare(_) | Self::Before | Self::After | Self::SameInstant => {
                return self.compare(class, linker, code);
            }
        }
        Ok(Vec::new())
    }

    fn compare<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        let date = linker.classes.builtin(class) == Some(OFFSET_DATE);
        if matches!(self, Self::Compare(true)) {
            code.push(W::LocalGet(1));
            linker.checked_cast(class, 1, code);
            code.push(W::Drop);
        }
        nonnull(1, linker, code);
        if matches!(self, Self::Compare(_)) {
            for local in [0, 1] {
                offset_seconds(
                    class,
                    if date { OFFSET } else { CLOCK_OFFSET },
                    local,
                    linker,
                    code,
                );
            }
            code.extend([W::I32Eq, W::If(BlockType::Empty)]);
            compare_local(class, date, linker, code)?;
            code.extend([W::Return, W::End]);
        }
        for local in [0, 1] {
            if date {
                field(class, SECONDS, local, code);
            } else {
                clock_nanos(class, local, linker, code);
                offset_seconds(class, CLOCK_OFFSET, local, linker, code);
                code.extend([
                    W::I64ExtendI32S,
                    W::I64Const(local_time::NANO),
                    W::I64Mul,
                    W::I64Sub,
                ]);
            }
        }
        let compare_long = instant::static_call(
            class,
            Builtin::Wrapper(Primitive::Long),
            "compare",
            "(JJ)I",
            linker,
        )?;
        code.push(W::Call(compare_long));
        if date {
            code.extend([
                W::LocalTee(2),
                W::I32Eqz,
                W::If(BlockType::Result(ValType::I32)),
            ]);
            field(class, NANOS, 0, code);
            field(class, NANOS, 1, code);
            code.extend([W::I32Sub, W::Else, W::LocalGet(2), W::End]);
        }
        match self {
            Self::Compare(_) => {
                code.extend([
                    W::LocalTee(2),
                    W::I32Eqz,
                    W::If(BlockType::Result(ValType::I32)),
                ]);
                compare_local(class, date, linker, code)?;
                code.extend([W::Else, W::LocalGet(2), W::End]);
            }
            Self::Before => code.extend([W::I32Const(0), W::I32LtS]),
            Self::After => code.extend([W::I32Const(0), W::I32GtS]),
            Self::SameInstant => code.push(W::I32Eqz),
            _ => unreachable!("offset comparison"),
        }
        Ok(vec![ValType::I32])
    }
}

fn with_time_offset<R: Read + Seek>(
    same_instant: bool,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    require_nonnull(1, "offset", linker, code);
    let equals = virtual_call(OFFSET_CLASS, "equals", "(Ljava/lang/Object;)Z", linker)?;
    field(class, CLOCK_OFFSET, 0, code);
    code.extend([
        W::LocalGet(1),
        W::Call(equals),
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::Return,
        W::End,
    ]);
    field(class, CLOCK_TIME, 0, code);
    if same_instant {
        let offset = linker.classes.load_builtin(OFFSET_CLASS);
        let plus = virtual_call(
            TIME_CLASS,
            "plusSeconds",
            "(J)Ljava/time/LocalTime;",
            linker,
        )?;
        field(offset, TOTAL_SECONDS, 1, code);
        field(class, CLOCK_OFFSET, 0, code);
        code.extend([
            cast(offset),
            W::StructGet {
                struct_type_index: offset,
                field_index: TOTAL_SECONDS,
            },
            W::I32Sub,
            W::I64ExtendI32S,
            W::Call(plus),
        ]);
    }
    code.extend([W::LocalGet(1), W::StructNew(class)]);
    Ok(())
}

fn prefix_zone<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    require_nonnull(0, "prefix", linker, code);
    require_nonnull(1, "offset", linker, code);
    let equals = linker.string_equals();
    code.extend([
        W::LocalGet(0),
        W::Call(concat::word("", linker)),
        W::Call(equals),
        W::If(BlockType::Empty),
        W::LocalGet(1),
        W::Return,
        W::End,
    ]);
    for (index, prefix) in ["GMT", "UTC", "UT"].into_iter().enumerate() {
        code.extend([
            W::LocalGet(0),
            W::Call(concat::word(prefix, linker)),
            W::Call(equals),
        ]);
        if index != 0 {
            code.push(W::I32Or);
        }
    }
    code.extend([
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::Call(concat::word(
            "prefix should be GMT, UTC or UT, is: ",
            linker,
        )),
        W::LocalGet(0),
        W::Call(linker.concatenate_strings(2)),
        W::LocalSet(2),
    ]);
    exceptions::throw_new_with_message(
        linker.exception(Builtin::IllegalArgumentException),
        W::LocalGet(2),
        code,
    );
    code.push(W::End);
    let offset = linker.classes.load_builtin(OFFSET_CLASS);
    field(offset, TOTAL_SECONDS, 1, code);
    code.extend([
        W::I32Eqz,
        W::If(BlockType::Result(PAYLOAD)),
        W::LocalGet(0),
        W::Else,
        W::LocalGet(0),
        W::LocalGet(1),
        W::Call(zone_id_call(linker)?),
        W::Call(linker.concatenate_strings(2)),
        W::End,
    ]);
    let zone_of = instant::static_call(
        class,
        ZoneId.builtin(),
        "of",
        "(Ljava/lang/String;)Ljava/time/ZoneId;",
        linker,
    )?;
    code.push(W::Call(zone_of));
    Ok(vec![PAYLOAD])
}

fn compare_local<R: Read + Seek>(
    class: u32,
    date: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    if date {
        let local = virtual_call(
            OFFSET_DATE,
            "toLocalDateTime",
            "()Ljava/time/LocalDateTime;",
            linker,
        )?;
        let compare = virtual_call(
            DATE_TIME_CLASS,
            "compareTo",
            "(Ljava/time/chrono/ChronoLocalDateTime;)I",
            linker,
        )?;
        code.extend([
            W::LocalGet(0),
            W::Call(local),
            W::LocalGet(1),
            W::Call(local),
            W::Call(compare),
        ]);
    } else {
        field(class, CLOCK_TIME, 0, code);
        field(class, CLOCK_TIME, 1, code);
        code.push(W::Call(virtual_call(
            TIME_CLASS,
            "compareTo",
            "(Ljava/time/LocalTime;)I",
            linker,
        )?));
    }
    Ok(())
}

pub(super) fn clock_nanos<R: Read + Seek>(
    class: u32,
    local: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let time = linker.classes.load_builtin(TIME_CLASS);
    field(class, CLOCK_TIME, local, code);
    code.extend([
        cast(time),
        W::StructGet {
            struct_type_index: time,
            field_index: 0,
        },
    ]);
}

fn now<R: Read + Seek>(
    class: u32,
    source: u8,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let clock = Clock.builtin();
    let owner = linker.classes.builtin(class).unwrap();
    let (clock_desc, instant_desc) = if owner == OFFSET_TIME {
        (TIME_CLOCK, TIME_INSTANT)
    } else {
        (OFFSET_CLOCK_NOW, OFFSET_AT_INSTANT)
    };
    if source != 2 {
        let factory = if source == 0 {
            instant::static_call(
                class,
                clock,
                "systemDefaultZone",
                "()Ljava/time/Clock;",
                linker,
            )?
        } else {
            code.push(W::LocalGet(0));
            instant::static_call(
                class,
                clock,
                "system",
                "(Ljava/time/ZoneId;)Ljava/time/Clock;",
                linker,
            )?
        };
        let now = instant::static_call(class, owner, "now", clock_desc, linker)?;
        code.extend([W::Call(factory), W::Call(now)]);
        return Ok(vec![]);
    }

    require_nonnull(0, "clock", linker, code);
    let instant = virtual_call(clock, "instant", TO_INSTANT, linker)?;
    let zone = virtual_call(clock, "getZone", GET_ZONE, linker)?;
    let factory = instant::static_call(class, owner, "ofInstant", instant_desc, linker)?;
    code.extend([
        W::LocalGet(0),
        W::Call(instant),
        W::LocalGet(0),
        W::Call(zone),
        W::Call(factory),
    ]);
    Ok(vec![])
}

pub(super) fn offset_seconds<R: Read + Seek>(
    class: u32,
    slot: u32,
    local: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let offset = linker.classes.load_builtin(OFFSET_CLASS);
    field(class, slot, local, code);
    code.extend([
        cast(offset),
        W::StructGet {
            struct_type_index: offset,
            field_index: TOTAL_SECONDS,
        },
    ]);
}
