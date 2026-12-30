//! Date-based changes resolve local wall time. Time-based changes keep the
//! original offset while computing the instant, then apply the zone rules.
use super::*;
use crate::wasm::{archive_runtime::chrono::Unit, bytecode::documents::nonnull};

const Z_UNIT: &str = "(JLjava/time/temporal/TemporalUnit;)Ljava/time/ZonedDateTime;";
const D_UNIT: &str = "(JLjava/time/temporal/TemporalUnit;)Ljava/time/OffsetDateTime;";
const T_UNIT: &str = "(JLjava/time/temporal/TemporalUnit;)Ljava/time/OffsetTime;";
const C_UNIT: &str = "(JLjava/time/temporal/TemporalUnit;)Ljava/time/chrono/ChronoZonedDateTime;";
const UNIT: &str = "(JLjava/time/temporal/TemporalUnit;)Ljava/time/temporal/Temporal;";
const Z_AMOUNT: &str = "(Ljava/time/temporal/TemporalAmount;)Ljava/time/ZonedDateTime;";
const D_AMOUNT: &str = "(Ljava/time/temporal/TemporalAmount;)Ljava/time/OffsetDateTime;";
const T_AMOUNT: &str = "(Ljava/time/temporal/TemporalAmount;)Ljava/time/OffsetTime;";
const C_AMOUNT: &str =
    "(Ljava/time/temporal/TemporalAmount;)Ljava/time/chrono/ChronoZonedDateTime;";
const AMOUNT: &str = "(Ljava/time/temporal/TemporalAmount;)Ljava/time/temporal/Temporal;";
const Z_CHANGE: &str = "(J)Ljava/time/ZonedDateTime;";
const D_CHANGE: &str = "(J)Ljava/time/OffsetDateTime;";
const T_CHANGE: &str = "(J)Ljava/time/OffsetTime;";
const UNTIL: &str = "(Ljava/time/temporal/Temporal;Ljava/time/temporal/TemporalUnit;)J";
const CHANGE_OFFSET: &str = "(Ljava/time/ZoneOffset;)Ljava/time/OffsetDateTime;";
const C_ZONE: &str = "(Ljava/time/ZoneId;)Ljava/time/chrono/ChronoZonedDateTime;";
const C_RESULT: &str = "()Ljava/time/chrono/ChronoZonedDateTime;";
const CHANGE_ZONE: &str = "(Ljava/time/ZoneId;)Ljava/time/ZonedDateTime;";
const TO_LOCAL: &str = "()Ljava/time/LocalDateTime;";

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Unit(bool),
    Amount(bool),
    Bridge(bool, bool),
    Scalar(bool, Unit),
    Until,
    Offset(bool),
    Overlap(bool, bool),
    LocalZone(bool),
    InstantBridge,
    FixedZone,
    Abstract,
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (Chrono, "withZoneSameLocal" | "withZoneSameInstant", C_ZONE) => Self::Abstract,
        (Chrono, "withEarlierOffsetAtOverlap" | "withLaterOffsetAtOverlap", C_RESULT) => Self::Abstract,
        (Zoned, "withEarlierOffsetAtOverlap" | "withLaterOffsetAtOverlap", ZONED | C_RESULT) => Self::Overlap(name == "withLaterOffsetAtOverlap", descriptor == C_RESULT),
        (Zoned, "withZoneSameLocal", CHANGE_ZONE | C_ZONE) => Self::LocalZone(descriptor == C_ZONE),
        (Zoned, "withZoneSameInstant", C_ZONE) => Self::InstantBridge,
        (Zoned, "withFixedOffsetZone", ZONED) => Self::FixedZone,
        (Zoned, "plus" | "minus", Z_UNIT) => Self::Unit(name == "minus"),
        (OffsetDateTime, "plus" | "minus", D_UNIT) => Self::Unit(name == "minus"),
        (OffsetTime, "plus" | "minus", T_UNIT) => Self::Unit(name == "minus"),
        (Zoned, "plus" | "minus", Z_AMOUNT) => Self::Amount(name == "minus"),
        (OffsetDateTime, "plus" | "minus", D_AMOUNT) => Self::Amount(name == "minus"),
        (OffsetTime, "plus" | "minus", T_AMOUNT) => Self::Amount(name == "minus"),
        (Chrono, "plus", C_UNIT) => Self::Abstract,
        (Chrono, "minus", C_UNIT) => Self::Unit(true),
        (Chrono, "plus" | "minus", C_AMOUNT) => Self::Amount(name == "minus"),
        (Zoned, "plus" | "minus", C_UNIT | C_AMOUNT) => Self::Bridge(name == "minus", descriptor == C_AMOUNT),
        (Zoned | Chrono | OffsetDateTime | OffsetTime, "plus" | "minus", UNIT | AMOUNT) => Self::Bridge(name == "minus", descriptor == AMOUNT),
        (Zoned | OffsetDateTime | OffsetTime, "until", UNTIL) => Self::Until,
        (OffsetDateTime, "withOffsetSameInstant" | "withOffsetSameLocal", CHANGE_OFFSET) => Self::Offset(name == "withOffsetSameInstant"),
        (Zoned, "plusYears" | "minusYears", Z_CHANGE) => Self::Scalar(name.starts_with("minus"), Unit::Years),
        (Zoned, "plusMonths" | "minusMonths", Z_CHANGE) => Self::Scalar(name.starts_with("minus"), Unit::Months),
        (Zoned, "plusWeeks" | "minusWeeks", Z_CHANGE) => Self::Scalar(name.starts_with("minus"), Unit::Weeks),
        (Zoned, "plusDays" | "minusDays", Z_CHANGE) => Self::Scalar(name.starts_with("minus"), Unit::Days),
        (Zoned, "plusHours" | "minusHours", Z_CHANGE) => Self::Scalar(name.starts_with("minus"), Unit::Hours),
        (Zoned, "plusMinutes" | "minusMinutes", Z_CHANGE) => Self::Scalar(name.starts_with("minus"), Unit::Minutes),
        (Zoned, "plusSeconds" | "minusSeconds", Z_CHANGE) => Self::Scalar(name.starts_with("minus"), Unit::Seconds),
        (Zoned, "plusNanos" | "minusNanos", Z_CHANGE) => Self::Scalar(name.starts_with("minus"), Unit::Nanos),
        (OffsetDateTime, "plusYears" | "minusYears", D_CHANGE) => Self::Scalar(name.starts_with("minus"), Unit::Years),
        (OffsetDateTime, "plusMonths" | "minusMonths", D_CHANGE) => Self::Scalar(name.starts_with("minus"), Unit::Months),
        (OffsetDateTime, "plusWeeks" | "minusWeeks", D_CHANGE) => Self::Scalar(name.starts_with("minus"), Unit::Weeks),
        (OffsetDateTime, "plusDays" | "minusDays", D_CHANGE) => Self::Scalar(name.starts_with("minus"), Unit::Days),
        (OffsetDateTime, "plusHours" | "minusHours", D_CHANGE) => Self::Scalar(name.starts_with("minus"), Unit::Hours),
        (OffsetDateTime, "plusMinutes" | "minusMinutes", D_CHANGE) => Self::Scalar(name.starts_with("minus"), Unit::Minutes),
        (OffsetDateTime, "plusSeconds" | "minusSeconds", D_CHANGE) => Self::Scalar(name.starts_with("minus"), Unit::Seconds),
        (OffsetDateTime, "plusNanos" | "minusNanos", D_CHANGE) => Self::Scalar(name.starts_with("minus"), Unit::Nanos),
        (OffsetTime, "plusHours" | "minusHours", T_CHANGE) => Self::Scalar(name.starts_with("minus"), Unit::Hours),
        (OffsetTime, "plusMinutes" | "minusMinutes", T_CHANGE) => Self::Scalar(name.starts_with("minus"), Unit::Minutes),
        (OffsetTime, "plusSeconds" | "minusSeconds", T_CHANGE) => Self::Scalar(name.starts_with("minus"), Unit::Seconds),
        (OffsetTime, "plusNanos" | "minusNanos", T_CHANGE) => Self::Scalar(name.starts_with("minus"), Unit::Nanos),
    }

    pub(super) fn access(self) -> u16 {
        PUBLIC
            | match self {
                Self::Bridge(..)
                | Self::Overlap(_, true)
                | Self::LocalZone(true)
                | Self::InstantBridge => BRIDGE | SYNTHETIC,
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
        let (unit, amount) = match kind {
            Zoned => (Z_UNIT, Z_AMOUNT),
            OffsetTime => (T_UNIT, T_AMOUNT),
            OffsetDateTime => (D_UNIT, D_AMOUNT),
            Chrono => (C_UNIT, C_AMOUNT),
            _ => unreachable!(),
        };
        match self {
            Self::Abstract => code.push(W::Unreachable),
            Self::InstantBridge => code.extend([
                W::LocalGet(0),
                W::LocalGet(1),
                W::Call(virtual_call(
                    Zoned.builtin(),
                    "withZoneSameInstant",
                    CHANGE_ZONE,
                    linker,
                )?),
            ]),
            Self::LocalZone(_) => {
                require_nonnull(1, "zone", linker, code);
                field(class, ZONE, 0, code);
                code.extend([
                    W::LocalGet(1),
                    W::Call(virtual_call(
                        ZoneId.builtin(),
                        "equals",
                        "(Ljava/lang/Object;)Z",
                        linker,
                    )?),
                    W::If(BlockType::Empty),
                    W::LocalGet(0),
                    W::Return,
                    W::End,
                    W::LocalGet(0),
                    W::Call(virtual_call(
                        Zoned.builtin(),
                        "toLocalDateTime",
                        TO_LOCAL,
                        linker,
                    )?),
                    W::LocalGet(1),
                ]);
                field(class, OFFSET, 0, code);
                code.push(W::Call(instant::static_call(
                    class,
                    Zoned.builtin(),
                    "ofLocal",
                    rules::OF_LOCAL,
                    linker,
                )?));
            }
            Self::Overlap(later, _) => return overlap(later, class, linker, code),
            Self::FixedZone => {
                fixed_guard(class, linker, code);
                for slot in [SECONDS, NANOS, OFFSET, OFFSET] {
                    field(class, slot, 0, code);
                }
                code.push(W::StructNew(class));
            }
            Self::Offset(instant) => offset(instant, class, linker, code)?,
            Self::Until => return until(kind, class, linker, code),
            Self::Bridge(sub, by_amount) => {
                let method = virtual_call(
                    kind.builtin(),
                    if sub { "minus" } else { "plus" },
                    if by_amount { amount } else { unit },
                    linker,
                )?;
                code.extend([W::LocalGet(0), W::LocalGet(1)]);
                if !by_amount {
                    code.push(W::LocalGet(2));
                }
                code.push(W::Call(method));
            }
            Self::Scalar(sub, u) => {
                let key = linker.object_constant(Builtin::ChronoUnit, u.name());
                code.extend([
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::Call(linker.initialize(key.owner)),
                    W::GlobalGet(key.index),
                    W::Call(virtual_call(
                        kind.builtin(),
                        if sub { "minus" } else { "plus" },
                        unit,
                        linker,
                    )?),
                ]);
            }
            Self::Unit(true) => {
                if kind == Chrono {
                    load_chronology(linker, code)?;
                }
                let add = virtual_call(kind.builtin(), "plus", unit, linker)?;
                code.extend([
                    W::LocalGet(1),
                    W::I64Const(i64::MIN),
                    W::I64Eq,
                    W::If(BlockType::Result(PAYLOAD)),
                    W::LocalGet(0),
                    W::I64Const(i64::MAX),
                    W::LocalGet(2),
                    W::Call(add),
                    W::I64Const(1),
                    W::LocalGet(2),
                    W::Call(add),
                    W::Else,
                    W::LocalGet(0),
                    W::I64Const(0),
                    W::LocalGet(1),
                    W::I64Sub,
                    W::LocalGet(2),
                    W::Call(add),
                    W::End,
                ]);
                if kind == Chrono {
                    validate_result(2, linker, code)?;
                }
            }
            Self::Unit(false) => {
                nonnull(2, linker, code);
                let chrono = linker.classes.load_builtin(Builtin::ChronoUnit);
                code.extend([
                    W::LocalGet(2),
                    W::RefTestNonNull(HeapType::Concrete(chrono)),
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                    W::LocalGet(2),
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::Call(virtual_call(
                        Builtin::Temporal(temporal::Class::Unit),
                        "addTo",
                        "(Ljava/time/temporal/Temporal;J)Ljava/time/temporal/Temporal;",
                        linker,
                    )?),
                ]);
                linker.bytecode_cast(class, 3, code);
                code.extend([W::Return, W::End]);
                return add_unit(kind, class, linker, code);
            }
            Self::Amount(sub) => {
                if kind == Chrono {
                    load_chronology(linker, code)?;
                    nonnull(1, linker, code);
                }
                if kind == Zoned {
                    require_nonnull(
                        1,
                        if sub {
                            "amountToSubtract"
                        } else {
                            "amountToAdd"
                        },
                        linker,
                        code,
                    );
                    // Resolve only once. Intermediate months may land in a gap.
                    let period = linker.classes.load_builtin(Builtin::Period);
                    code.extend([
                        W::LocalGet(1),
                        W::RefTestNonNull(HeapType::Concrete(period)),
                        W::If(BlockType::Empty),
                        W::LocalGet(0),
                        W::Call(virtual_call(
                            Zoned.builtin(),
                            "toLocalDateTime",
                            TO_LOCAL,
                            linker,
                        )?),
                        W::LocalGet(1),
                        W::Call(virtual_call(
                            Builtin::LocalDateTime,
                            if sub { "minus" } else { "plus" },
                            "(Ljava/time/temporal/TemporalAmount;)Ljava/time/LocalDateTime;",
                            linker,
                        )?),
                    ]);
                    resolve_local(class, linker, code)?;
                    code.extend([W::Return, W::End]);
                }
                code.extend([
                    W::LocalGet(1),
                    W::LocalGet(0),
                    W::Call(virtual_call(
                        Builtin::Temporal(temporal::Class::Amount),
                        if sub { "subtractFrom" } else { "addTo" },
                        "(Ljava/time/temporal/Temporal;)Ljava/time/temporal/Temporal;",
                        linker,
                    )?),
                ]);
                if kind == Chrono {
                    validate_result(1, linker, code)?;
                } else {
                    linker.bytecode_cast(class, 1, code);
                }
            }
        }
        Ok(vec![])
    }
}

// ChronoZonedDateTime evaluates the chronology before invoking user code.
pub(super) fn load_chronology<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.extend([
        W::LocalGet(0),
        W::Call(virtual_call(
            Chrono.builtin(),
            "getChronology",
            "()Ljava/time/chrono/Chronology;",
            linker,
        )?),
    ]);
    Ok(())
}

// Stack input is the original chronology followed by the Temporal result.
// OpenJDK requires its internal implementation even for ISO callbacks.
pub(super) fn validate_result<R: Read + Seek>(
    temp: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    validate_chronology(Chrono.builtin(), ChronoImpl.builtin(), temp, linker, code)
}

// The interface return type alone cannot distinguish two calendars
// backed by ChronoLocalDateTimeImpl.
pub(in crate::wasm::bytecode) fn validate_local_adjustment<R: Read + Seek>(
    temp: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let api = Builtin::ChronoLocalDateTime;
    code.extend([
        W::LocalSet(temp),
        W::LocalGet(0),
        W::Call(virtual_call(api, "getChronology", "()Ljava/time/chrono/Chronology;", linker)?),
        W::LocalGet(temp),
    ]);
    validate_chronology(api, local_date::Class::ChronoStamp.builtin(), temp, linker, code)
}

// Consumes the expected chronology and the candidate temporal. Local 0 is
// scratch space after the caller has finished using the original receiver.
pub(in crate::wasm::bytecode) fn validate_chronology<R: Read + Seek>(
    api: Builtin,
    implementation: Builtin,
    temp: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let target = linker.classes.load_builtin(implementation);
    linker.bytecode_cast(target, temp, code);
    code.push(W::Drop);
    nonnull(temp, linker, code);
    code.extend([
        W::LocalSet(0),
        W::LocalGet(0),
        W::LocalGet(temp),
        W::Call(virtual_call(
            api,
            "getChronology",
            "()Ljava/time/chrono/Chronology;",
            linker,
        )?),
        W::Call(virtual_call(
            Builtin::Object,
            "equals",
            "(Ljava/lang/Object;)Z",
            linker,
        )?),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    let id = virtual_call(Chronology.builtin(), "getId", GET_ID, linker)?;
    code.extend([
        W::Call(concat::word("Chronology mismatch, required: ", linker)),
        W::LocalGet(0),
        W::Call(id),
        W::Call(concat::word(", actual: ", linker)),
        W::LocalGet(temp),
        W::Call(virtual_call(
            api,
            "getChronology",
            "()Ljava/time/chrono/Chronology;",
            linker,
        )?),
        W::Call(id),
        W::Call(linker.concatenate_strings(4)),
        W::LocalSet(0),
    ]);
    exceptions::throw_new_with_message(
        linker.exception(Builtin::ClassCastException),
        W::LocalGet(0),
        code,
    );
    code.extend([W::End, W::LocalGet(temp)]);
    Ok(())
}

pub(super) fn resolve_local<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    field(class, ZONE, 0, code);
    field(class, OFFSET, 0, code);
    code.push(W::Call(instant::static_call(
        class,
        Zoned.builtin(),
        "ofLocal",
        rules::OF_LOCAL,
        linker,
    )?));
    Ok(())
}

fn add_unit<R: Read + Seek>(
    kind: Class,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let (target, getter, desc, plus) = if kind == OffsetTime {
        (
            Builtin::LocalTime,
            "toLocalTime",
            "()Ljava/time/LocalTime;",
            "(JLjava/time/temporal/TemporalUnit;)Ljava/time/LocalTime;",
        )
    } else {
        (
            Builtin::LocalDateTime,
            "toLocalDateTime",
            TO_LOCAL,
            "(JLjava/time/temporal/TemporalUnit;)Ljava/time/LocalDateTime;",
        )
    };
    code.extend([
        W::LocalGet(0),
        W::Call(virtual_call(kind.builtin(), getter, desc, linker)?),
        W::LocalTee(3),
        W::LocalGet(1),
        W::LocalGet(2),
        W::Call(virtual_call(target, "plus", plus, linker)?),
        W::LocalSet(4),
    ]);
    if kind == Zoned {
        code.extend([
            W::LocalGet(2),
            W::Call(virtual_call(
                Builtin::ChronoUnit,
                "isDateBased",
                "()Z",
                linker,
            )?),
            W::If(BlockType::Result(PAYLOAD)),
            W::LocalGet(4),
        ]);
        resolve_local(class, linker, code)?;
        code.extend([W::Else, W::LocalGet(4)]);
        field(class, OFFSET, 0, code);
        field(class, ZONE, 0, code);
        code.extend([
            W::Call(instant::static_call(
                class,
                Zoned.builtin(),
                "ofInstant",
                rules::LOCAL_OFFSET_ZONE,
                linker,
            )?),
            W::End,
        ]);
    } else {
        resolve_fixed(kind, class, target, 3, linker, code)?;
    }
    Ok(vec![PAYLOAD; 2])
}

fn offset<R: Read + Seek>(
    same_instant: bool,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    require_nonnull(1, "offset", linker, code);
    field(class, OFFSET, 0, code);
    code.extend([
        W::LocalGet(1),
        W::Call(virtual_call(
            ZoneOffset.builtin(),
            "equals",
            "(Ljava/lang/Object;)Z",
            linker,
        )?),
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::Return,
        W::End,
    ]);
    let owner = OffsetDateTime.builtin();
    let (get, desc, make) = if same_instant {
        ("toInstant", TO_INSTANT, offset_values::OFFSET_AT_INSTANT)
    } else {
        ("toLocalDateTime", TO_LOCAL, offset_values::DATE_FACTORY)
    };
    code.extend([
        W::LocalGet(0),
        W::Call(virtual_call(owner, get, desc, linker)?),
        W::LocalGet(1),
        W::Call(instant::static_call(
            class,
            owner,
            if same_instant { "ofInstant" } else { "of" },
            make,
            linker,
        )?),
    ]);
    Ok(())
}

fn until<R: Read + Seek>(
    kind: Class,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let owner = kind.builtin();
    let from = match kind {
        Zoned => "(Ljava/time/temporal/TemporalAccessor;)Ljava/time/ZonedDateTime;",
        OffsetDateTime => "(Ljava/time/temporal/TemporalAccessor;)Ljava/time/OffsetDateTime;",
        OffsetTime => "(Ljava/time/temporal/TemporalAccessor;)Ljava/time/OffsetTime;",
        _ => unreachable!(),
    };
    let chrono = linker.classes.load_builtin(Builtin::ChronoUnit);
    code.extend([
        W::LocalGet(1),
        W::Call(instant::static_call(class, owner, "from", from, linker)?),
        W::LocalSet(1),
        W::LocalGet(2),
        W::RefTestNonNull(HeapType::Concrete(chrono)),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(2),
        W::LocalGet(0),
        W::LocalGet(1),
        W::Call(virtual_call(
            Builtin::Temporal(temporal::Class::Unit),
            "between",
            "(Ljava/time/temporal/Temporal;Ljava/time/temporal/Temporal;)J",
            linker,
        )?),
        W::Return,
        W::End,
    ]);
    if kind == OffsetTime {
        for local in [1, 0] {
            offset_values::clock_nanos(class, local, linker, code);
            offset_values::offset_seconds(class, offset_values::CLOCK_OFFSET, local, linker, code);
            code.extend([
                W::I64ExtendI32S,
                W::I64Const(local_time::NANO),
                W::I64Mul,
                W::I64Sub,
            ]);
        }
        code.extend([W::I64Sub, W::LocalSet(3)]);
        for u in [
            Unit::Nanos,
            Unit::Micros,
            Unit::Millis,
            Unit::Seconds,
            Unit::Minutes,
            Unit::Hours,
            Unit::HalfDays,
        ] {
            let (secs, nanos) = u.duration();
            field(chrono, 1, 2, code);
            code.extend([
                W::I32Const(u as i32),
                W::I32Eq,
                W::If(BlockType::Empty),
                W::LocalGet(3),
                W::I64Const(secs * local_time::NANO + i64::from(nanos)),
                W::I64DivS,
                W::Return,
                W::End,
            ]);
        }
        code.push(W::Call(concat::word("Unsupported unit: ", linker)));
        concat::object_string(2, linker, code)?;
        code.extend([W::Call(linker.concatenate_strings(2)), W::LocalSet(2)]);
        exceptions::throw_new_with_message(
            linker.exception(UnsupportedField.builtin()),
            W::LocalGet(2),
            code,
        );
        return Ok(vec![ValType::I64]);
    }
    let (change, descriptor, slot) = if kind == Zoned {
        (
            "withZoneSameInstant",
            "(Ljava/time/ZoneId;)Ljava/time/ZonedDateTime;",
            ZONE,
        )
    } else {
        ("withOffsetSameInstant", CHANGE_OFFSET, OFFSET)
    };
    let normalize = virtual_call(owner, change, descriptor, linker)?;
    // At the representable date limits, normalizing the end may overflow.
    // In that case normalize the start to the end's zone instead.
    code.push(W::Block(BlockType::Empty));
    exceptions::open_catch(code);
    code.push(W::LocalGet(1));
    field(class, slot, 0, code);
    code.extend([W::Call(normalize), W::LocalSet(1), W::Br(2)]);
    exceptions::close_catch(code);
    let error = linker.exception(Builtin::DateTimeException);
    code.extend([
        W::LocalTee(3),
        W::RefTestNonNull(HeapType::Concrete(error)),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(3),
        W::Throw(TAG),
        W::End,
        W::LocalGet(0),
    ]);
    field(class, slot, 1, code);
    code.extend([W::Call(normalize), W::LocalSet(0), W::End]);
    if kind == Zoned {
        let offset = virtual_call(
            owner,
            "toOffsetDateTime",
            "()Ljava/time/OffsetDateTime;",
            linker,
        )?;
        code.extend([
            W::LocalGet(2),
            W::Call(virtual_call(
                Builtin::ChronoUnit,
                "isDateBased",
                "()Z",
                linker,
            )?),
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::LocalGet(0),
            W::Call(offset),
            W::LocalGet(1),
            W::Call(offset),
            W::LocalGet(2),
            W::Call(virtual_call(
                OffsetDateTime.builtin(),
                "until",
                UNTIL,
                linker,
            )?),
            W::Return,
            W::End,
        ]);
    }
    let local = virtual_call(owner, "toLocalDateTime", TO_LOCAL, linker)?;
    code.extend([
        W::LocalGet(0),
        W::Call(local),
        W::LocalGet(1),
        W::Call(local),
        W::LocalGet(2),
        W::Call(virtual_call(
            Builtin::LocalDateTime,
            "until",
            UNTIL,
            linker,
        )?),
    ]);
    Ok(vec![PAYLOAD])
}

fn fixed_guard<R: Read + Seek>(class: u32, linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    field(class, ZONE, 0, code);
    let offset = linker.classes.load_builtin(ZoneOffset.builtin());
    code.extend([
        W::RefTestNonNull(HeapType::Concrete(offset)),
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::Return,
        W::End,
    ]);
}

fn overlap<R: Read + Seek>(
    later: bool,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    fixed_guard(class, linker, code);
    field(class, ZONE, 0, code);
    rules::zone_text(linker, code)?;
    // Keep the wall-clock second stable when switching between valid offsets.
    field(class, SECONDS, 0, code);
    offset_value(class, 0, linker, code);
    code.extend([
        W::LocalTee(1),
        W::I64ExtendI32S,
        W::I64Add,
        W::LocalTee(2),
        W::Call(linker.import(Import::ZonedLocalOffsets)),
        W::LocalSet(4),
        W::LocalSet(3),
        W::I32Const(abi::LOCAL_FOLD),
        W::I32Ne,
    ]);
    let selected = if later { 4 } else { 3 };
    code.extend([
        W::LocalGet(selected),
        W::LocalGet(1),
        W::I32Eq,
        W::I32Or,
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::Return,
        W::End,
        W::LocalGet(2),
        W::LocalGet(selected),
        W::I64ExtendI32S,
        W::I64Sub,
    ]);
    field(class, NANOS, 0, code);
    new_offset(selected, linker, code)?;
    field(class, ZONE, 0, code);
    code.push(W::StructNew(class));
    Ok(vec![ValType::I32, ValType::I64, ValType::I32, ValType::I32])
}

// Consecutive reference locals hold the original and updated local time.
pub(super) fn resolve_fixed<R: Read + Seek>(
    kind: Class,
    class: u32,
    target: Builtin,
    first: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.extend([
        W::LocalGet(first),
        W::LocalGet(first + 1),
        W::Call(virtual_call(
            target,
            "equals",
            "(Ljava/lang/Object;)Z",
            linker,
        )?),
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::Return,
        W::End,
        W::LocalGet(first + 1),
        W::LocalGet(0),
        W::Call(virtual_call(
            kind.builtin(),
            "getOffset",
            GET_OFFSET,
            linker,
        )?),
        W::Call(instant::static_call(
            class,
            kind.builtin(),
            "of",
            if kind == OffsetTime {
                offset_values::TIME_FACTORY
            } else {
                offset_values::DATE_FACTORY
            },
            linker,
        )?),
    ]);
    Ok(())
}
