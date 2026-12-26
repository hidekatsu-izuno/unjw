//! Chronology-aware natural ordering, timeline comparators and zoned defaults.
use super::*;
use crate::wasm::bytecode::{Value, boxing::Primitive, documents::nonnull};
const CHRONO: Builtin = Chrono.builtin();
const LOCAL: &str = "()Ljava/time/chrono/ChronoLocalDateTime;";
const DATE: &str = "()Ljava/time/chrono/ChronoLocalDate;";
const TIME: &str = "()Ljava/time/LocalTime;";
const COMPARE: &str = "(Ljava/time/chrono/ChronoZonedDateTime;)I";
const FROM: &str = "(Ljava/time/temporal/TemporalAccessor;)Ljava/time/chrono/ChronoZonedDateTime;";

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Local(bool),
    Epoch,
    Instant,
    From,
    Factory,
    Order,
    CalendarInit,
    CalendarEquals,
    CalendarHash,
    CalendarText,
    Calendar(bool),
    Compare(bool),
    Abstract,
}
impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (Chrono, "from", FROM) => Self::From,
        (Chrono, "toLocalDate", DATE) => Self::Local(true),
        (Chrono, "toLocalTime", TIME) => Self::Local(false),
        (Chrono, "toEpochSecond", TO_EPOCH) => Self::Epoch,
        (Chrono, "toInstant", TO_INSTANT) => Self::Instant,
        (Chrono, "compareTo", COMPARE | "(Ljava/lang/Object;)I") => Self::Compare(descriptor != COMPARE),
        (Chrono, "isSupported", "(Ljava/time/temporal/TemporalField;)Z") => Self::Abstract,
        (Chrono, "equals", "(Ljava/lang/Object;)Z") => Self::Abstract,
        (Chrono, "hashCode", "()I") => Self::Abstract,
        (Chrono, "toString", GET_ID) => Self::Abstract,
        (Chrono | OffsetDateTime, "timeLineOrder", "()Ljava/util/Comparator;") => Self::Factory,
        (AbstractChronology, "<init>", "()V") => Self::CalendarInit,
        (AbstractChronology, "equals", "(Ljava/lang/Object;)Z") => Self::CalendarEquals,
        (AbstractChronology, "hashCode", "()I") => Self::CalendarHash,
        (AbstractChronology, "toString", GET_ID) => Self::CalendarText,
        (Chronology, "equals", "(Ljava/lang/Object;)Z") => Self::Abstract,
        (Chronology, "hashCode", "()I") => Self::Abstract,
        (Chronology, "toString", GET_ID) => Self::Abstract,
        (Chronology, "compareTo", CALENDAR_COMPARE) => Self::Abstract,
        (AbstractChronology, "compareTo", CALENDAR_COMPARE) => Self::Calendar(false),
        (Chronology | AbstractChronology, "compareTo", "(Ljava/lang/Object;)I") => Self::Calendar(true),
        (DateOrder | StampOrder | ChronoOrder | OffsetOrder, "compare", "(Ljava/lang/Object;Ljava/lang/Object;)I") => Self::Order,
    }
    pub(super) fn access(self) -> u16 {
        if matches!(self, Self::CalendarInit) {
            return crate::java::classfile::PROTECTED;
        }
        PUBLIC
            | match self {
                Self::Factory | Self::From => STATIC,
                Self::Abstract => ABSTRACT,
                Self::Compare(true) | Self::Calendar(true) => BRIDGE | SYNTHETIC,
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
            Self::From => {
                chronology::from_temporal(Chrono.builtin(), linker, code)?;
                return Ok(vec![PAYLOAD]);
            }
            Self::Local(date) => {
                let (name, desc) = if date {
                    ("toLocalDate", DATE)
                } else {
                    ("toLocalTime", TIME)
                };
                code.extend([
                    W::LocalGet(0),
                    W::Call(virtual_call(CHRONO, "toLocalDateTime", LOCAL, linker)?),
                    W::Call(virtual_call(
                        Builtin::ChronoLocalDateTime,
                        name,
                        desc,
                        linker,
                    )?),
                ]);
            }
            Self::Epoch | Self::Instant => {
                // Concrete ISO values already store epoch seconds and nanos.
                let zoned = linker.classes.load_builtin(Zoned.builtin());
                code.extend([
                    W::LocalGet(0),
                    W::RefTestNonNull(HeapType::Concrete(zoned)),
                    W::If(BlockType::Empty),
                ]);
                field(zoned, SECONDS, 0, code);
                if matches!(self, Self::Instant) {
                    field(zoned, NANOS, 0, code);
                    code.extend([W::I64ExtendI32S, W::Call(instant_factory(class, linker)?)]);
                }
                code.extend([W::Return, W::End, W::LocalGet(0)]);
                if matches!(self, Self::Instant) {
                    code.push(W::Call(virtual_call(
                        CHRONO,
                        "toEpochSecond",
                        TO_EPOCH,
                        linker,
                    )?));
                    nano(CHRONO, 0, linker, code)?;
                    code.extend([W::I64ExtendI32S, W::Call(instant_factory(class, linker)?)]);
                } else {
                    code.extend([
                        W::Call(virtual_call(CHRONO, "toLocalDate", DATE, linker)?),
                        W::Call(virtual_call(
                            local_date::Class::Chrono.builtin(),
                            "toEpochDay",
                            "()J",
                            linker,
                        )?),
                        W::I64Const(86400),
                        W::I64Mul,
                        W::LocalGet(0),
                        W::Call(virtual_call(CHRONO, "toLocalTime", TIME, linker)?),
                        W::Call(virtual_call(
                            Builtin::LocalTime,
                            "toSecondOfDay",
                            "()I",
                            linker,
                        )?),
                        W::I64ExtendI32S,
                        W::I64Add,
                        W::LocalGet(0),
                        W::Call(virtual_call(CHRONO, "getOffset", GET_OFFSET, linker)?),
                        W::Call(virtual_call(
                            ZoneOffset.builtin(),
                            "getTotalSeconds",
                            "()I",
                            linker,
                        )?),
                        W::I64ExtendI32S,
                        W::I64Sub,
                    ]);
                }
            }
            Self::Factory => {
                factory(
                    if kind == Chrono {
                        ChronoOrder
                    } else {
                        OffsetOrder
                    },
                    linker,
                    code,
                );
            }
            Self::CalendarInit => {}
            Self::CalendarEquals => {
                let base = AbstractChronology.builtin();
                let ty = linker.builtin_instance(base);
                code.extend([
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::RefEq,
                    W::If(BlockType::Result(ValType::I32)),
                    W::I32Const(1),
                    W::Else,
                    W::LocalGet(1),
                    W::RefTestNonNull(HeapType::Concrete(ty)),
                    W::If(BlockType::Result(ValType::I32)),
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::Call(virtual_call(base, "compareTo", CALENDAR_COMPARE, linker)?),
                    W::I32Eqz,
                    W::Else,
                    W::I32Const(0),
                    W::End,
                    W::End,
                ]);
            }
            Self::CalendarText | Self::CalendarHash => {
                code.extend([
                    W::LocalGet(0),
                    W::Call(virtual_call(Chronology.builtin(), "getId", GET_ID, linker)?),
                ]);
                if matches!(self, Self::CalendarHash) {
                    code.extend([
                        W::Call(virtual_call(Builtin::String, "hashCode", "()I", linker)?),
                        W::LocalGet(0),
                        W::Call(virtual_call(
                            Builtin::Object,
                            "getClass",
                            "()Ljava/lang/Class;",
                            linker,
                        )?),
                        W::Call(virtual_call(Builtin::Object, "hashCode", "()I", linker)?),
                        W::I32Xor,
                    ]);
                }
            }
            Self::Calendar(bridge) => {
                let calendar = Chronology.builtin();
                if bridge {
                    code.extend([W::LocalGet(0), W::LocalGet(1)]);
                    let ty = linker.classes.load_builtin(calendar);
                    linker.checked_cast(ty, 1, code);
                    code.push(W::Call(virtual_call(
                        calendar,
                        "compareTo",
                        CALENDAR_COMPARE,
                        linker,
                    )?));
                } else {
                    nonnull(1, linker, code);
                    let id = virtual_call(calendar, "getId", GET_ID, linker)?;
                    code.extend([
                        W::LocalGet(0),
                        W::Call(id),
                        W::LocalGet(1),
                        W::Call(id),
                        W::Call(virtual_call(
                            Builtin::String,
                            "compareTo",
                            "(Ljava/lang/String;)I",
                            linker,
                        )?),
                    ]);
                }
            }
            Self::Order if matches!(kind, DateOrder | StampOrder) => {
                let timed = kind == StampOrder;
                let ty = linker.classes.load_builtin(if timed {
                    Builtin::ChronoLocalDateTime
                } else {
                    LOCAL_DATE_TYPE
                });
                for i in [1, 2] {
                    code.push(W::LocalGet(i));
                    linker.checked_cast(ty, i, code);
                    code.push(W::Drop);
                }
                nonnull(1, linker, code);
                nonnull(2, linker, code);
                timeline(timed, 1, linker, code)?;
                return Ok(vec![ValType::I32]);
            }
            Self::Compare(true) => {
                code.extend([W::LocalGet(0), W::LocalGet(1)]);
                linker.checked_cast(class, 1, code);
                code.push(W::Call(virtual_call(CHRONO, "compareTo", COMPARE, linker)?));
            }
            Self::Compare(false) | Self::Order => {
                let first = u32::from(matches!(self, Self::Order));
                let owner = if kind == OffsetOrder {
                    OffsetDateTime.builtin()
                } else {
                    CHRONO
                };
                let ty = linker.classes.load_builtin(owner);
                let temp = first + 2;
                for index in first..temp {
                    if first == 1 {
                        code.push(W::LocalGet(index));
                        linker.checked_cast(ty, index, code);
                        code.push(W::Drop);
                    }
                    nonnull(index, linker, code);
                }
                let long = instant::static_call(
                    class,
                    Builtin::Wrapper(Primitive::Long),
                    "compare",
                    "(JJ)I",
                    linker,
                )?;
                if kind == OffsetOrder {
                    for i in first..temp {
                        offset_values::offset_seconds(ty, OFFSET, i, linker, code);
                    }
                    code.extend([W::I32Eq, W::If(BlockType::Empty)]);
                    local_compare(owner, first, linker, code)?;
                    code.extend([W::Return, W::End]);
                }
                let epoch = virtual_call(owner, "toEpochSecond", TO_EPOCH, linker)?;
                for i in first..temp {
                    code.extend([W::LocalGet(i), W::Call(epoch)]);
                }
                code.push(W::Call(long));
                return_if_nonzero(temp, code);
                for i in first..temp {
                    nano(owner, i, linker, code)?;
                    if kind == ChronoOrder {
                        code.push(W::I64ExtendI32S);
                    }
                }
                code.push(if kind == ChronoOrder {
                    W::Call(long)
                } else {
                    W::I32Sub
                });
                if kind == Chrono {
                    return_if_nonzero(temp, code);
                    local_compare(owner, first, linker, code)?;
                    return_if_nonzero(temp, code);
                    let zone = virtual_call(owner, "getZone", GET_ZONE, linker)?;
                    let id = virtual_call(ZoneId.builtin(), "getId", GET_ID, linker)?;
                    for i in first..temp {
                        code.extend([W::LocalGet(i), W::Call(zone), W::Call(id)]);
                    }
                    code.push(W::Call(virtual_call(
                        Builtin::String,
                        "compareTo",
                        "(Ljava/lang/String;)I",
                        linker,
                    )?));
                    break_tie(owner, linker, code)?;
                }
                return Ok(vec![ValType::I32]);
            }
        }
        Ok(vec![])
    }
}
fn instant_factory<R: Read + Seek>(class: u32, linker: &mut Linker<R>) -> Result<u32> {
    instant::static_call(
        class,
        Builtin::Instant,
        "ofEpochSecond",
        "(JJ)Ljava/time/Instant;",
        linker,
    )
}
pub(super) fn nano<R: Read + Seek>(
    owner: Builtin,
    index: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.extend([
        W::LocalGet(index),
        W::Call(virtual_call(owner, "toLocalTime", TIME, linker)?),
        W::Call(virtual_call(Builtin::LocalTime, "getNano", "()I", linker)?),
    ]);
    Ok(())
}
fn local_compare<R: Read + Seek>(
    owner: Builtin,
    first: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let desc = if owner == CHRONO {
        LOCAL
    } else {
        "()Ljava/time/LocalDateTime;"
    };
    let getter = virtual_call(owner, "toLocalDateTime", desc, linker)?;
    code.extend([
        W::LocalGet(first),
        W::Call(getter),
        W::LocalGet(first + 1),
        W::Call(getter),
        W::Call(virtual_call(
            Builtin::ChronoLocalDateTime,
            "compareTo",
            "(Ljava/time/chrono/ChronoLocalDateTime;)I",
            linker,
        )?),
    ]);
    Ok(())
}
fn return_if_nonzero(temp: u32, code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalTee(temp),
        W::If(BlockType::Empty),
        W::LocalGet(temp),
        W::Return,
        W::End,
    ]);
}

const LOCAL_DATE_TYPE: Builtin = Builtin::LocalDate(local_date::Class::Chrono);
const CALENDAR_COMPARE: &str = "(Ljava/time/chrono/Chronology;)I";

pub(in crate::wasm::bytecode) fn factory<R: Read + Seek>(
    kind: Class,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let ty = linker.builtin_instance(kind.builtin());
    let key = format!("{}/timeLineOrder", kind.name());
    let cache = linker.builtin_global(&key, Value::Ref(ty));
    crate::wasm::bytecode::resource::load_or_init_default(ty, cache, code);
}

// Timeline predicates ignore chronology, even for dates overriding compareTo.
pub(in crate::wasm::bytecode) fn timeline<R: Read + Seek>(
    timed: bool,
    first: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let compare = instant::static_call(
        0,
        Builtin::Wrapper(Primitive::Long),
        "compare",
        "(JJ)I",
        linker,
    )?;
    let epoch = virtual_call(LOCAL_DATE_TYPE, "toEpochDay", "()J", linker)?;
    let stamp = Builtin::ChronoLocalDateTime;
    for i in first..first + 2 {
        code.push(W::LocalGet(i));
        if timed {
            code.push(W::Call(virtual_call(stamp, "toLocalDate", DATE, linker)?));
        }
        code.push(W::Call(epoch));
    }
    code.push(W::Call(compare));
    if timed {
        let time = virtual_call(stamp, "toLocalTime", TIME, linker)?;
        let nano = virtual_call(Builtin::LocalTime, "toNanoOfDay", "()J", linker)?;
        code.extend([
            W::LocalTee(first + 2),
            W::If(BlockType::Result(ValType::I32)),
            W::LocalGet(first + 2),
            W::Else,
        ]);
        for i in first..first + 2 {
            code.extend([W::LocalGet(i), W::Call(time), W::Call(nano)]);
        }
        code.extend([W::Call(compare), W::End]);
    }
    Ok(())
}

pub(in crate::wasm::bytecode) fn break_tie<R: Read + Seek>(
    owner: Builtin,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    return_if_nonzero(2, code);
    let calendar = virtual_call(
        owner,
        "getChronology",
        "()Ljava/time/chrono/Chronology;",
        linker,
    )?;
    code.extend([
        W::LocalGet(0),
        W::Call(calendar),
        W::LocalGet(1),
        W::Call(calendar),
        W::Call(virtual_call(
            Chronology.builtin(),
            "compareTo",
            CALENDAR_COMPARE,
            linker,
        )?),
    ]);
    Ok(())
}
