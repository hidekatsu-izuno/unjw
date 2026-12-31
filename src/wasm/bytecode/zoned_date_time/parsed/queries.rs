//! Common TemporalQueries singleton instances and their extraction rules.

use super::*;
use crate::wasm::bytecode::Value;

#[derive(Clone, Copy, Debug)]
pub(in crate::wasm::bytecode) enum Kind {
    ZoneId,
    Zone,
    Offset,
    LocalDate,
    LocalTime,
    Precision,
    Chronology,
    LeapSecond,
    ExcessDays,
}

pub(super) fn factory<R: Read + Seek>(
    kind: Kind,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let class = linker.builtin_instance(QueryValue.builtin());
    let value = linker.builtin_global(
        &format!("java/time/temporal/TemporalQueries/{kind:?}"),
        Value::Ref(class),
    );
    code.extend([
        W::GlobalGet(value),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::I32Const(kind as i32),
        W::StructNew(class),
        W::GlobalSet(value),
        W::End,
        W::GlobalGet(value),
    ]);
}

// The interface defaults must dispatch to the application's accessors, even
// when the implementation does not expose the corresponding ChronoFields.
pub(super) fn chrono_zoned<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let query = linker.classes.load_builtin(QueryValue.builtin());
    guard(query, code);
    for (kind, name, descriptor) in [
        (Kind::ZoneId, "getZone", GET_ZONE),
        (Kind::Zone, "getZone", GET_ZONE),
        (Kind::Offset, "getOffset", GET_OFFSET),
        (Kind::LocalTime, "toLocalTime", "()Ljava/time/LocalTime;"),
        (
            Kind::Chronology,
            "getChronology",
            "()Ljava/time/chrono/Chronology;",
        ),
    ] {
        field(query, 0, 1, code);
        code.extend([
            W::I32Const(kind as i32),
            W::I32Eq,
            W::If(BlockType::Empty),
            W::LocalGet(0),
            W::Call(virtual_call(Chrono.builtin(), name, descriptor, linker)?),
            W::Return,
            W::End,
        ]);
    }
    field(query, 0, 1, code);
    let nanos = linker.object_constant(Builtin::ChronoUnit, "NANOS");
    code.extend([
        W::I32Const(Kind::Precision as i32),
        W::I32Eq,
        W::If(BlockType::Empty),
        W::Call(linker.initialize(nanos.owner)),
        W::GlobalGet(nanos.index),
        W::Return,
        W::End,
        W::End,
    ]);
    query_from(linker, code)
}

// Chronology interfaces must consult the implementation's accessors, even
// when it exposes no standard time fields through getLong.
pub(in crate::wasm::bytecode) fn chrono_local_query<R: Read + Seek>(
    time: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    crate::wasm::bytecode::documents::nonnull(1, linker, code);
    let query = linker.classes.load_builtin(QueryValue.builtin());
    let owner = if time {
        Builtin::ChronoLocalDateTime
    } else {
        local_date::Class::Chrono.builtin()
    };
    guard(query, code);
    for kind in [
        Kind::ZoneId,
        Kind::Zone,
        Kind::Offset,
        Kind::LocalTime,
        Kind::Chronology,
        Kind::Precision,
    ] {
        field(query, 0, 1, code);
        code.extend([W::I32Const(kind as i32), W::I32Eq, W::If(BlockType::Empty)]);
        match kind {
            Kind::LocalTime if time => code.extend([
                W::LocalGet(0),
                W::Call(virtual_call(
                    owner,
                    "toLocalTime",
                    "()Ljava/time/LocalTime;",
                    linker,
                )?),
            ]),
            Kind::Chronology => code.extend([
                W::LocalGet(0),
                W::Call(virtual_call(
                    owner,
                    "getChronology",
                    "()Ljava/time/chrono/Chronology;",
                    linker,
                )?),
            ]),
            Kind::Precision => {
                let unit = linker
                    .object_constant(Builtin::ChronoUnit, if time { "NANOS" } else { "DAYS" });
                code.extend([
                    W::Call(linker.initialize(unit.owner)),
                    W::GlobalGet(unit.index),
                ]);
            }
            _ => code.push(W::RefNull(NULL_REF)),
        }
        code.extend([W::Return, W::End]);
    }
    code.push(W::End);
    query_from(linker, code)
}

// zoneId, chronology and precision delegate back to TemporalAccessor.query.
// Handle them before queryFrom so the default implementation terminates.
pub(in crate::wasm::bytecode) fn default_query<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    crate::wasm::bytecode::documents::nonnull(1, linker, code);
    let query = linker.classes.load_builtin(QueryValue.builtin());
    guard(query, code);
    for kind in [
        Kind::ZoneId,
        Kind::Offset,
        Kind::Chronology,
        Kind::Precision,
        Kind::LocalDate,
        Kind::LocalTime,
    ] {
        field(query, 0, 1, code);
        code.extend([W::I32Const(kind as i32), W::I32Eq, W::If(BlockType::Empty)]);
        let date = local_date::Class::Date.builtin();
        match kind {
            Kind::ZoneId => {
                receiver(Parsed.builtin(), linker, code);
                field(
                    linker.classes.load_builtin(Parsed.builtin()),
                    ZONE_ID,
                    0,
                    code,
                );
                code.extend([W::Return, W::End]);
                receiver(Zoned.builtin(), linker, code);
                code.extend([
                    W::LocalGet(0),
                    W::Call(virtual_call(Zoned.builtin(), "getZone", GET_ZONE, linker)?),
                    W::Return,
                    W::End,
                ]);
            }
            Kind::Chronology => {
                receiver(Parsed.builtin(), linker, code);
                let parsed = linker.classes.load_builtin(Parsed.builtin());
                field(parsed, CALENDAR, 0, code);
                code.extend([W::Return, W::End]);
                for owner in [
                    date,
                    local_date::Class::Year.builtin(),
                    local_date::Class::YearMonth.builtin(),
                    local_date::Class::MonthDay.builtin(),
                    Builtin::LocalDateTime,
                    Zoned.builtin(),
                    OffsetDateTime.builtin(),
                ] {
                    receiver(owner, linker, code);
                    iso(linker, code);
                    code.extend([W::Return, W::End]);
                }
            }
            Kind::Precision => {
                for owner in [
                    date,
                    local_date::Class::Year.builtin(),
                    local_date::Class::YearMonth.builtin(),
                    Builtin::Instant,
                    Builtin::LocalTime,
                    Builtin::LocalDateTime,
                    Zoned.builtin(),
                    OffsetTime.builtin(),
                    OffsetDateTime.builtin(),
                ] {
                    receiver(owner, linker, code);
                    let unit = linker.object_constant(
                        Builtin::ChronoUnit,
                        match owner {
                            Builtin::LocalDate(local_date::Class::Year) => "YEARS",
                            Builtin::LocalDate(local_date::Class::YearMonth) => "MONTHS",
                            Builtin::LocalDate(local_date::Class::Date) => "DAYS",
                            _ => "NANOS",
                        },
                    );
                    code.extend([
                        W::Call(linker.initialize(unit.owner)),
                        W::GlobalGet(unit.index),
                        W::Return,
                        W::End,
                    ]);
                }
            }
            Kind::Offset => {
                // A numeric zone ID is itself an offset, even before field
                // resolution. Named fixed zones such as UTC are not offsets.
                receiver(Parsed.builtin(), linker, code);
                let parsed = linker.classes.load_builtin(Parsed.builtin());
                // Parsed.query(offset) converts the stored Long with intValue.
                // TemporalAccessor.get would validate the full long first.
                code.extend([W::Block(BlockType::Empty), W::Block(BlockType::Result(ValType::I64))]);
                field(parsed, 0, 0, code);
                code.extend([
                    W::RefAsNonNull,
                    W::I32Const(Field::OffsetSeconds as i32),
                    W::I32Const(i32::from(linker.classes.target_release())),
                    W::Call(linker.import(Import::ZonedTemporalFieldValue)),
                    W::BrIf(0),
                    W::Drop,
                    W::Br(1),
                    W::End,
                    W::I32WrapI64,
                    W::Call(instant::static_call(
                        parsed,
                        ZoneOffset.builtin(),
                        "ofTotalSeconds",
                        "(I)Ljava/time/ZoneOffset;",
                        linker,
                    )?),
                    W::Return,
                    W::End,
                ]);
                field(parsed, ZONE_ID, 0, code);
                let offset = linker.classes.load_builtin(ZoneOffset.builtin());
                code.extend([
                    W::RefTestNonNull(HeapType::Concrete(offset)),
                    W::If(BlockType::Empty),
                ]);
                field(parsed, ZONE_ID, 0, code);
                code.extend([W::Return, W::End, W::End, W::End]);
                continue;
            }
            Kind::LocalDate | Kind::LocalTime => {
                receiver(
                    if matches!(kind, Kind::LocalDate) {
                        date
                    } else {
                        Builtin::LocalTime
                    },
                    linker,
                    code,
                );
                code.extend([W::LocalGet(0), W::Return, W::End, W::End]);
                continue;
            }
            _ => unreachable!(),
        }
        code.extend([W::RefNull(NULL_REF), W::Return, W::End]);
    }
    code.push(W::End);
    query_from(linker, code)
}

fn query_from<R: Read + Seek>(linker: &mut Linker<R>, code: &mut Vec<W<'static>>) -> Result<()> {
    code.extend([
        W::LocalGet(1),
        W::LocalGet(0),
        W::Call(virtual_call(
            TEMPORAL_QUERY,
            "queryFrom",
            QUERY_FROM,
            linker,
        )?),
    ]);
    Ok(())
}

fn receiver<R: Read + Seek>(owner: Builtin, linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    let class = linker.classes.load_builtin(owner);
    code.extend([
        W::LocalGet(0),
        W::RefTestNonNull(HeapType::Concrete(class)),
        W::If(BlockType::Empty),
    ]);
}

pub(super) fn from<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    require_nonnull(1, "temporal", linker, code);
    let parsed = linker.classes.load_builtin(Parsed.builtin());
    for kind in [Kind::LeapSecond, Kind::ExcessDays] {
        let leap = matches!(kind, Kind::LeapSecond);
        field(class, 0, 0, code);
        code.extend([
            W::I32Const(kind as i32),
            W::I32Eq,
            W::If(BlockType::Empty),
            W::LocalGet(1),
            W::RefTestNonNull(HeapType::Concrete(parsed)),
            W::If(BlockType::Result(ValType::I32)),
        ]);
        field(parsed, 0, 1, code);
        code.extend([
            W::RefAsNonNull,
            W::I32Const(i32::from(leap)),
            W::Call(linker.import(Import::ZonedParsedInfo)),
            W::Else,
            W::I32Const(0),
            W::End,
        ]);
        let result = if leap {
            instant::static_call(
                class,
                Builtin::Wrapper(crate::wasm::bytecode::boxing::Primitive::Boolean),
                "valueOf",
                "(Z)Ljava/lang/Boolean;",
                linker,
            )?
        } else {
            instant::static_call(
                class,
                Builtin::Period,
                "ofDays",
                "(I)Ljava/time/Period;",
                linker,
            )?
        };
        code.extend([W::Call(result), W::Return, W::End]);
    }
    let query = virtual_call(ACCESSOR, "query", QUERY, linker)?;
    for kind in [Kind::Zone, Kind::Offset, Kind::LocalDate, Kind::LocalTime] {
        field(class, 0, 0, code);
        code.extend([W::I32Const(kind as i32), W::I32Eq, W::If(BlockType::Empty)]);
        match kind {
            Kind::Zone => {
                for name in ["zoneId", "offset"] {
                    let factory =
                        instant::static_call(class, Queries.builtin(), name, FACTORY, linker)?;
                    code.extend([
                        W::LocalGet(1),
                        W::Call(factory),
                        W::Call(query),
                        W::LocalTee(2),
                        W::RefIsNull,
                        W::I32Eqz,
                        W::If(BlockType::Empty),
                        W::LocalGet(2),
                        W::Return,
                        W::End,
                    ]);
                }
                code.extend([W::RefNull(NULL_REF), W::Return]);
            }
            Kind::Offset => offset(linker, code)?,
            Kind::LocalDate | Kind::LocalTime => {
                local(matches!(kind, Kind::LocalDate), linker, code)?
            }
            _ => unreachable!(),
        }
        code.extend([W::RefNull(NULL_REF), W::Return, W::End]);
    }
    code.extend([W::LocalGet(1), W::LocalGet(0), W::Call(query)]);
    Ok(vec![PAYLOAD])
}

pub(super) fn offset_time<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    require_nonnull(0, "temporal", linker, code);
    code.extend([
        W::LocalGet(0),
        W::RefTestNonNull(HeapType::Concrete(class)),
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::Return,
        W::End,
    ]);
    exceptions::open_catch(code);
    let time = instant::static_call(
        class,
        Builtin::LocalTime,
        "from",
        "(Ljava/time/temporal/TemporalAccessor;)Ljava/time/LocalTime;",
        linker,
    )?;
    let offset = offset_from(class, linker)?;
    code.extend([
        W::LocalGet(0),
        W::Call(time),
        W::LocalGet(0),
        W::Call(offset),
        W::StructNew(linker.builtin_instance(OffsetTime.builtin())),
        W::Return,
    ]);
    local_time::close_from_catch(OffsetTime.builtin(), linker, code)?;
    Ok(vec![PAYLOAD; 2])
}

fn offset_from<R: Read + Seek>(class: u32, linker: &mut Linker<R>) -> Result<u32> {
    instant::static_call(
        class,
        ZoneOffset.builtin(),
        "from",
        "(Ljava/time/temporal/TemporalAccessor;)Ljava/time/ZoneOffset;",
        linker,
    )
}

pub(super) fn offset_date_time<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    require_nonnull(0, "temporal", linker, code);
    code.extend([
        W::LocalGet(0),
        W::RefTestNonNull(HeapType::Concrete(class)),
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::Return,
        W::End,
    ]);
    exceptions::open_catch(code);
    code.extend([
        W::LocalGet(0),
        W::Call(offset_from(class, linker)?),
        W::LocalSet(1),
    ]);
    let accessor_query = virtual_call(ACCESSOR, "query", QUERY, linker)?;
    for (query, result, local) in [
        ("localDate", local_date::Class::Date.builtin(), 2),
        ("localTime", Builtin::LocalTime, 3),
    ] {
        let factory = instant::static_call(class, Queries.builtin(), query, FACTORY, linker)?;
        code.extend([W::LocalGet(0), W::Call(factory), W::Call(accessor_query)]);
        let ty = linker.classes.load_builtin(result);
        linker.checked_cast(ty, local, code);
        code.push(W::LocalSet(local));
    }
    let factory = instant::static_call(
        class,
        OffsetDateTime.builtin(),
        "of",
        "(Ljava/time/LocalDate;Ljava/time/LocalTime;Ljava/time/ZoneOffset;)Ljava/time/OffsetDateTime;",
        linker,
    )?;
    let at_instant = instant::static_call(
        class,
        OffsetDateTime.builtin(),
        "ofInstant",
        "(Ljava/time/Instant;Ljava/time/ZoneId;)Ljava/time/OffsetDateTime;",
        linker,
    )?;
    let instant = instant::static_call(
        class,
        Builtin::Instant,
        "from",
        "(Ljava/time/temporal/TemporalAccessor;)Ljava/time/Instant;",
        linker,
    )?;
    code.extend([
        W::LocalGet(2),
        W::RefIsNull,
        W::LocalGet(3),
        W::RefIsNull,
        W::I32Or,
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::Call(instant),
        W::LocalGet(1),
        W::Call(at_instant),
        W::Return,
        W::End,
        W::LocalGet(2),
        W::LocalGet(3),
        W::LocalGet(1),
        W::Call(factory),
        W::Return,
    ]);
    local_time::close_from_catch(OffsetDateTime.builtin(), linker, code)?;
    Ok(vec![PAYLOAD; 3])
}

fn offset<R: Read + Seek>(linker: &mut Linker<R>, code: &mut Vec<W<'static>>) -> Result<()> {
    let offset = linker.classes.load_builtin(ZoneOffset.builtin());
    guard(offset, code);
    code.extend([W::LocalGet(1), W::Return, W::End]);
    for builtin in [
        Zoned.builtin(),
        OffsetDateTime.builtin(),
        OffsetTime.builtin(),
    ] {
        let class = linker.classes.load_builtin(builtin);
        let getter = virtual_call(builtin, "getOffset", GET_OFFSET, linker)?;
        guard(class, code);
        code.extend([W::LocalGet(1), W::Call(getter), W::Return, W::End]);
    }
    by_field(Field::OffsetSeconds, linker, code)?;
    let factory = instant::static_call(
        0,
        ZoneOffset.builtin(),
        "ofTotalSeconds",
        "(I)Ljava/time/ZoneOffset;",
        linker,
    )?;
    code.extend([W::Call(factory), W::Return, W::End]);
    Ok(())
}

fn local<R: Read + Seek>(
    date: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let (name, descriptor, field) = if date {
        ("toLocalDate", "()Ljava/time/LocalDate;", Field::EpochDay)
    } else {
        ("toLocalTime", "()Ljava/time/LocalTime;", Field::NanoOfDay)
    };
    let mut sources = vec![
        Builtin::LocalDateTime,
        Zoned.builtin(),
        OffsetDateTime.builtin(),
    ];
    if !date {
        sources.push(OffsetTime.builtin());
    }
    for builtin in sources {
        let class = linker.classes.load_builtin(builtin);
        let getter = virtual_call(builtin, name, descriptor, linker)?;
        guard(class, code);
        code.extend([W::LocalGet(1), W::Call(getter), W::Return, W::End]);
    }
    by_field(field, linker, code)?;
    let factory = if date {
        instant::static_call(
            0,
            local_date::Class::Date.builtin(),
            "ofEpochDay",
            "(J)Ljava/time/LocalDate;",
            linker,
        )?
    } else {
        instant::static_call(
            0,
            Builtin::LocalTime,
            "ofNanoOfDay",
            "(J)Ljava/time/LocalTime;",
            linker,
        )?
    };
    code.extend([W::Call(factory), W::Return, W::End]);
    Ok(())
}

fn by_field<R: Read + Seek>(
    field: Field,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let supports = virtual_call(ACCESSOR, "isSupported", SUPPORTS, linker)?;
    let get = if matches!(field, Field::OffsetSeconds) {
        virtual_call(
            ACCESSOR,
            "get",
            "(Ljava/time/temporal/TemporalField;)I",
            linker,
        )?
    } else {
        virtual_call(ACCESSOR, "getLong", LONG, linker)?
    };
    code.push(W::LocalGet(1));
    chrono_field(field, linker, code);
    code.extend([W::Call(supports), W::If(BlockType::Empty), W::LocalGet(1)]);
    chrono_field(field, linker, code);
    code.push(W::Call(get));
    Ok(())
}

fn guard(class: u32, code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalGet(1),
        W::RefTestNonNull(HeapType::Concrete(class)),
        W::If(BlockType::Empty),
    ]);
}
