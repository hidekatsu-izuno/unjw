//! Field replacement, adjustment and truncation of offset and zoned values.
use super::*;
use crate::wasm::{archive_runtime::chrono::Field, bytecode::documents::nonnull};

const WITH: &str = "(Ljava/time/temporal/TemporalField;J)Ljava/time/temporal/Temporal;";
const CHRONO_WITH: &str =
    "(Ljava/time/temporal/TemporalField;J)Ljava/time/chrono/ChronoZonedDateTime;";
const ADJUST: &str = "(Ljava/time/temporal/TemporalAdjuster;)Ljava/time/temporal/Temporal;";
const CHRONO_ADJUST: &str =
    "(Ljava/time/temporal/TemporalAdjuster;)Ljava/time/chrono/ChronoZonedDateTime;";
const ZONED_ADJUST: &str = "(Ljava/time/temporal/TemporalAdjuster;)Ljava/time/ZonedDateTime;";
const APPLY: &str = "(Ljava/time/temporal/Temporal;)Ljava/time/temporal/Temporal;";
const ZONED_WITH: &str = "(Ljava/time/temporal/TemporalField;J)Ljava/time/ZonedDateTime;";
const DATE_WITH: &str = "(Ljava/time/temporal/TemporalField;J)Ljava/time/OffsetDateTime;";
const TIME_WITH: &str = "(Ljava/time/temporal/TemporalField;J)Ljava/time/OffsetTime;";
const FIELD: Builtin = Builtin::Temporal(temporal::Class::Field);
const TEMPORAL: Builtin = Builtin::Temporal(temporal::Class::Temporal);

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Field(bool),
    Adjust(bool),
    Into,
    Set(&'static str),
    Truncate,
    Abstract,
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (Chrono, "with", CHRONO_WITH) => Self::Abstract,
        (Chrono, "with", WITH) => Self::Field(true),
        (Chrono, "with", ADJUST | CHRONO_ADJUST) => Self::Adjust(descriptor == ADJUST),
        (Zoned, "with", CHRONO_ADJUST) => Self::Adjust(true),
        (Zoned, "with", ZONED_WITH | CHRONO_WITH | WITH) => Self::Field(descriptor != ZONED_WITH),
        (OffsetDateTime, "with", DATE_WITH | WITH) => Self::Field(descriptor != DATE_WITH),
        (OffsetTime, "with", TIME_WITH | WITH) => Self::Field(descriptor != TIME_WITH),
        (OffsetDateTime, "with", "(Ljava/time/temporal/TemporalAdjuster;)Ljava/time/OffsetDateTime;" | ADJUST) => Self::Adjust(descriptor == ADJUST),
        (OffsetTime, "with", "(Ljava/time/temporal/TemporalAdjuster;)Ljava/time/OffsetTime;" | ADJUST) => Self::Adjust(descriptor == ADJUST),
        (OffsetTime | OffsetDateTime | ZoneOffset, "adjustInto", APPLY) => Self::Into,
        (Zoned, "withYear", "(I)Ljava/time/ZonedDateTime;") => Self::Set("withYear"),
        (Zoned, "withMonth", "(I)Ljava/time/ZonedDateTime;") => Self::Set("withMonth"),
        (Zoned, "withDayOfMonth", "(I)Ljava/time/ZonedDateTime;") => Self::Set("withDayOfMonth"),
        (Zoned, "withDayOfYear", "(I)Ljava/time/ZonedDateTime;") => Self::Set("withDayOfYear"),
        (Zoned, "withHour", "(I)Ljava/time/ZonedDateTime;") => Self::Set("withHour"),
        (Zoned, "withMinute", "(I)Ljava/time/ZonedDateTime;") => Self::Set("withMinute"),
        (Zoned, "withSecond", "(I)Ljava/time/ZonedDateTime;") => Self::Set("withSecond"),
        (Zoned, "withNano", "(I)Ljava/time/ZonedDateTime;") => Self::Set("withNano"),
        (Zoned, "truncatedTo", "(Ljava/time/temporal/TemporalUnit;)Ljava/time/ZonedDateTime;") => Self::Truncate,
        (OffsetDateTime, "withYear", "(I)Ljava/time/OffsetDateTime;") => Self::Set("withYear"),
        (OffsetDateTime, "withMonth", "(I)Ljava/time/OffsetDateTime;") => Self::Set("withMonth"),
        (OffsetDateTime, "withDayOfMonth", "(I)Ljava/time/OffsetDateTime;") => Self::Set("withDayOfMonth"),
        (OffsetDateTime, "withDayOfYear", "(I)Ljava/time/OffsetDateTime;") => Self::Set("withDayOfYear"),
        (OffsetDateTime, "withHour", "(I)Ljava/time/OffsetDateTime;") => Self::Set("withHour"),
        (OffsetDateTime, "withMinute", "(I)Ljava/time/OffsetDateTime;") => Self::Set("withMinute"),
        (OffsetDateTime, "withSecond", "(I)Ljava/time/OffsetDateTime;") => Self::Set("withSecond"),
        (OffsetDateTime, "withNano", "(I)Ljava/time/OffsetDateTime;") => Self::Set("withNano"),
        (OffsetDateTime, "truncatedTo", "(Ljava/time/temporal/TemporalUnit;)Ljava/time/OffsetDateTime;") => Self::Truncate,
        (OffsetTime, "withHour", "(I)Ljava/time/OffsetTime;") => Self::Set("withHour"),
        (OffsetTime, "withMinute", "(I)Ljava/time/OffsetTime;") => Self::Set("withMinute"),
        (OffsetTime, "withSecond", "(I)Ljava/time/OffsetTime;") => Self::Set("withSecond"),
        (OffsetTime, "withNano", "(I)Ljava/time/OffsetTime;") => Self::Set("withNano"),
        (OffsetTime, "truncatedTo", "(Ljava/time/temporal/TemporalUnit;)Ljava/time/OffsetTime;") => Self::Truncate,
    }

    pub(super) fn access(self) -> u16 {
        PUBLIC
            | match self {
                Self::Field(true) | Self::Adjust(true) => BRIDGE | SYNTHETIC,
                Self::Abstract => ABSTRACT,
                _ => 0,
            }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        kind: Class,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        match self {
            Self::Abstract => code.push(W::Unreachable),
            Self::Field(true) => {
                let desc = match kind {
                    Zoned => ZONED_WITH,
                    Chrono => CHRONO_WITH,
                    OffsetTime => TIME_WITH,
                    OffsetDateTime => DATE_WITH,
                    _ => unreachable!(),
                };
                code.extend([
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::LocalGet(2),
                    W::Call(virtual_call(kind.builtin(), "with", desc, linker)?),
                ]);
            }
            Self::Adjust(true) => {
                let desc = match kind {
                    Zoned => ZONED_ADJUST,
                    Chrono => CHRONO_ADJUST,
                    OffsetTime => "(Ljava/time/temporal/TemporalAdjuster;)Ljava/time/OffsetTime;",
                    OffsetDateTime => {
                        "(Ljava/time/temporal/TemporalAdjuster;)Ljava/time/OffsetDateTime;"
                    }
                    _ => unreachable!(),
                };
                code.extend([
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::Call(virtual_call(kind.builtin(), "with", desc, linker)?),
                ]);
            }
            Self::Adjust(false) => {
                if kind == Chrono {
                    arithmetic::load_chronology(linker, code)?;
                }
                nonnull(1, linker, code);
                if kind != Chrono {
                    code.extend([
                        W::LocalGet(1),
                        W::RefTestNonNull(HeapType::Concrete(class)),
                        W::If(BlockType::Empty),
                        W::LocalGet(1),
                        W::Return,
                        W::End,
                    ]);
                }
                code.extend([
                    W::LocalGet(1),
                    W::LocalGet(0),
                    W::Call(virtual_call(
                        Builtin::Temporal(temporal::Class::Adjuster),
                        "adjustInto",
                        APPLY,
                        linker,
                    )?),
                ]);
                if kind == Chrono {
                    arithmetic::validate_result(1, linker, code)?;
                } else {
                    linker.bytecode_cast(class, 1, code);
                }
            }
            Self::Into => apply(kind, linker, code)?,
            Self::Field(false) | Self::Set(_) | Self::Truncate => {
                return change(self, kind, class, linker, code);
            }
        }
        Ok(vec![])
    }
}

fn apply<R: Read + Seek>(
    kind: Class,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let get = virtual_call(
        kind.builtin(),
        "getLong",
        "(Ljava/time/temporal/TemporalField;)J",
        linker,
    )?;
    let with = virtual_call(TEMPORAL, "with", WITH, linker)?;
    code.push(W::LocalGet(1));
    let fields: &[_] = match kind {
        ZoneOffset => &[Field::OffsetSeconds],
        OffsetTime => &[Field::NanoOfDay, Field::OffsetSeconds],
        OffsetDateTime => &[Field::EpochDay, Field::NanoOfDay, Field::OffsetSeconds],
        _ => unreachable!(),
    };
    for f in fields {
        let key = linker.object_constant(Builtin::ChronoField, f.name());
        code.extend([
            W::Call(linker.initialize(key.owner)),
            W::GlobalGet(key.index),
            W::LocalGet(0),
            W::GlobalGet(key.index),
            W::Call(get),
            W::Call(with),
        ]);
    }
    Ok(())
}

fn change<R: Read + Seek>(
    method: Method,
    kind: Class,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let (target, getter, desc) = if kind == OffsetTime {
        (Builtin::LocalTime, "toLocalTime", "()Ljava/time/LocalTime;")
    } else {
        (
            Builtin::LocalDateTime,
            "toLocalDateTime",
            "()Ljava/time/LocalDateTime;",
        )
    };
    let first = if matches!(method, Method::Field(_)) {
        special_fields(kind, class, linker, code)?;
        3
    } else {
        2
    };
    code.extend([
        W::LocalGet(0),
        W::Call(virtual_call(kind.builtin(), getter, desc, linker)?),
        W::LocalTee(first),
        W::LocalGet(1),
    ]);
    let (name, signature) = match method {
        Method::Field(_) => {
            code.push(W::LocalGet(2));
            (
                "with",
                if kind == OffsetTime {
                    "(Ljava/time/temporal/TemporalField;J)Ljava/time/LocalTime;"
                } else {
                    "(Ljava/time/temporal/TemporalField;J)Ljava/time/LocalDateTime;"
                },
            )
        }
        Method::Truncate => (
            "truncatedTo",
            if kind == OffsetTime {
                "(Ljava/time/temporal/TemporalUnit;)Ljava/time/LocalTime;"
            } else {
                "(Ljava/time/temporal/TemporalUnit;)Ljava/time/LocalDateTime;"
            },
        ),
        Method::Set(name) => (
            name,
            if kind == OffsetTime {
                "(I)Ljava/time/LocalTime;"
            } else {
                "(I)Ljava/time/LocalDateTime;"
            },
        ),
        _ => unreachable!(),
    };
    code.push(W::Call(virtual_call(target, name, signature, linker)?));
    if kind == Zoned {
        arithmetic::resolve_local(class, linker, code)?;
        Ok(vec![PAYLOAD])
    } else {
        code.push(W::LocalSet(first + 1));
        arithmetic::resolve_fixed(kind, class, target, first, linker, code)?;
        Ok(vec![PAYLOAD; 2])
    }
}

fn special_fields<R: Read + Seek>(
    kind: Class,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    nonnull(1, linker, code);
    let chrono = linker.classes.load_builtin(Builtin::ChronoField);
    // Custom fields must receive the original object, including its zone.
    code.extend([
        W::LocalGet(1),
        W::RefTestNonNull(HeapType::Concrete(chrono)),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(1),
        W::LocalGet(0),
        W::LocalGet(2),
        W::Call(virtual_call(
            FIELD,
            "adjustInto",
            "(Ljava/time/temporal/Temporal;J)Ljava/time/temporal/Temporal;",
            linker,
        )?),
    ]);
    linker.bytecode_cast(class, 3, code);
    code.extend([W::Return, W::End]);
    let offset = linker.object_constant(Builtin::ChronoField, "OFFSET_SECONDS");
    code.extend([
        W::Call(linker.initialize(offset.owner)),
        W::GlobalGet(offset.index),
        W::LocalGet(1),
        W::RefEq,
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::LocalGet(1),
        W::LocalGet(2),
        W::Call(virtual_call(
            Builtin::ChronoField,
            "checkValidIntValue",
            "(J)I",
            linker,
        )?),
        W::Call(instant::static_call(
            class,
            ZoneOffset.builtin(),
            "ofTotalSeconds",
            OFFSET_TOTAL,
            linker,
        )?),
    ]);
    let (name, desc) = match kind {
        Zoned => ("with", ZONED_ADJUST),
        OffsetTime => (
            "withOffsetSameLocal",
            "(Ljava/time/ZoneOffset;)Ljava/time/OffsetTime;",
        ),
        OffsetDateTime => (
            "withOffsetSameLocal",
            "(Ljava/time/ZoneOffset;)Ljava/time/OffsetDateTime;",
        ),
        _ => unreachable!(),
    };
    code.extend([
        W::Call(virtual_call(kind.builtin(), name, desc, linker)?),
        W::Return,
        W::End,
    ]);
    if kind != OffsetTime {
        let seconds = linker.object_constant(Builtin::ChronoField, "INSTANT_SECONDS");
        code.extend([
            W::GlobalGet(seconds.index),
            W::LocalGet(1),
            W::RefEq,
            W::If(BlockType::Empty),
            W::LocalGet(2),
        ]);
        field(class, NANOS, 0, code);
        code.extend([
            W::I64ExtendI32S,
            W::Call(instant::static_call(
                class,
                Builtin::Instant,
                "ofEpochSecond",
                "(JJ)Ljava/time/Instant;",
                linker,
            )?),
        ]);
        field(class, if kind == Zoned { ZONE } else { OFFSET }, 0, code);
        code.extend([
            W::Call(instant::static_call(
                class,
                kind.builtin(),
                "ofInstant",
                if kind == Zoned {
                    AT_INSTANT
                } else {
                    offset_values::OFFSET_AT_INSTANT
                },
                linker,
            )?),
            W::Return,
            W::End,
        ]);
    }
    Ok(())
}
