//! Immutable year, month, and day amounts with ISO and custom chronologies.

mod amount;
mod calendar;

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, HeapType, Instruction as W, ValType};

use crate::{
    java::classfile::{BRIDGE, PUBLIC, STATIC, SYNTHETIC},
    wasm::archive_runtime::Import,
};

use super::{
    Body, Value,
    boxing::Primitive,
    collections,
    concat::{object_string, word},
    documents::{field, virtual_call},
    exceptions::{self, Builtin, PAYLOAD},
    instant::static_call,
    language,
    link::Linker,
    local_date, temporal, zoned_date_time,
};

pub(super) const FIELDS: &[ValType] = &[ValType::I32; 3];
pub(super) const YEARS: u32 = 0;
pub(super) const MONTHS: u32 = 1;
pub(super) const DAYS: u32 = 2;
const CUSTOM: Builtin = zoned_date_time::Class::PeriodImpl.builtin();
const CALENDAR: u32 = 3;
const OF: &str = "(III)Ljava/time/Period;";
const SCALAR: &str = "(I)Ljava/time/Period;";
const SHIFT: &str = "(J)Ljava/time/Period;";
const RESULT: &str = "()Ljava/time/Period;";
use super::chrono::local::{HIJRAH, JAPANESE, MINGUO, THAI};
const YEAR: Builtin = Builtin::LocalDate(local_date::Class::Year);
const YEAR_MONTH: Builtin = Builtin::LocalDate(local_date::Class::YearMonth);
const DATE: Builtin = Builtin::LocalDate(local_date::Class::Date);
const MATH: Builtin = Builtin::Language(language::Class::Math);
const CHRONO: Builtin = Builtin::Temporal(temporal::Class::ChronoPeriod);
const AMOUNT: Builtin = Builtin::Temporal(temporal::Class::Amount);
const TEMPORAL: Builtin = Builtin::Temporal(temporal::Class::Temporal);
const CHRONO_DATE: Builtin = Builtin::LocalDate(local_date::Class::Chrono);
const FROM: &str = "(Ljava/time/temporal/TemporalAmount;)Ljava/time/Period;";
const CHRONO_FROM: &str = "(Ljava/time/temporal/TemporalAmount;)Ljava/time/chrono/ChronoPeriod;";
const CHRONO_UNTIL: &str = "(Ljava/time/chrono/ChronoLocalDate;)Ljava/time/chrono/ChronoPeriod;";
const CHRONOLOGY: &str = "()Ljava/time/chrono/Chronology;";
const APPLY: &str = "(Ljava/time/temporal/Temporal;)Ljava/time/temporal/Temporal;";
const TEMPORAL_AMOUNT: &str = "(Ljava/time/temporal/TemporalAmount;)Ljava/time/temporal/Temporal;";
const DATE_AMOUNT: &str = "(Ljava/time/temporal/TemporalAmount;)Ljava/time/LocalDate;";
const TIME_AMOUNT: &str = "(Ljava/time/temporal/TemporalAmount;)Ljava/time/LocalTime;";
const DATE_TIME_AMOUNT: &str = "(Ljava/time/temporal/TemporalAmount;)Ljava/time/LocalDateTime;";
const CHRONO_DATE_AMOUNT: &str =
    "(Ljava/time/temporal/TemporalAmount;)Ljava/time/chrono/ChronoLocalDate;";
const CHRONO_TIME_AMOUNT: &str =
    "(Ljava/time/temporal/TemporalAmount;)Ljava/time/chrono/ChronoLocalDateTime;";
type Class = Builtin;

#[derive(Clone, Copy)]
pub(super) enum Method {
    Custom(calendar::Op),
    From,
    Combine(bool),
    Chronology,
    Apply(bool),
    Bridge(&'static str, &'static str, bool),
    ChronoBetween,
    ChronoSign(bool),
    ChronoNegate,
    Until(bool),
    Adjust(bool, bool),
    Parse,
    Of,
    Unit(u32),
    Weeks,
    Between,
    Get(u32),
    GetUnit,
    Units,
    Months,
    Zero,
    Negative,
    With(u32),
    Shift(u32, bool),
    Multiply(bool),
    Normalize,
    Equals(bool),
    Hash(bool),
    Text(bool),
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (CUSTOM, "getChronology", CHRONOLOGY) => Self::Get(CALENDAR),
        (CUSTOM, "plus" | "minus", CHRONO_FROM) => Self::Custom(calendar::Op::Combine(name=="minus")),
        (CUSTOM, "multipliedBy", "(I)Ljava/time/chrono/ChronoPeriod;") => Self::Custom(calendar::Op::Scale),
        (CUSTOM, "normalized", "()Ljava/time/chrono/ChronoPeriod;") => Self::Custom(calendar::Op::Normalize),
        (CUSTOM, "addTo" | "subtractFrom", APPLY) => Self::Custom(calendar::Op::Apply(name=="subtractFrom")),
        (Builtin::Period, "from", FROM) => Self::From,
        (Builtin::Period, "plus" | "minus", FROM) => Self::Combine(name=="minus"),
        (Builtin::Period, "getChronology", "()Ljava/time/chrono/IsoChronology;") => Self::Chronology,
        (Builtin::Period, "addTo" | "subtractFrom", APPLY) => Self::Apply(name=="subtractFrom"),
        (Builtin::Period, "plus", CHRONO_FROM) => Self::Bridge("plus",FROM,true),
        (Builtin::Period, "minus", CHRONO_FROM) => Self::Bridge("minus",FROM,true),
        (Builtin::Period, "getChronology", CHRONOLOGY) => Self::Bridge("getChronology","()Ljava/time/chrono/IsoChronology;",false),
        (Builtin::Period, "multipliedBy", "(I)Ljava/time/chrono/ChronoPeriod;") => Self::Bridge("multipliedBy",SCALAR,true),
        (Builtin::Period, "normalized", "()Ljava/time/chrono/ChronoPeriod;") => Self::Bridge("normalized",RESULT,false),
        (Builtin::Period, "negated", "()Ljava/time/chrono/ChronoPeriod;") => Self::Bridge("negated",RESULT,false),
        (CHRONO, "between", "(Ljava/time/chrono/ChronoLocalDate;Ljava/time/chrono/ChronoLocalDate;)Ljava/time/chrono/ChronoPeriod;") => Self::ChronoBetween,
        (CHRONO, "isZero" | "isNegative", "()Z") => Self::ChronoSign(name=="isNegative"),
        (CHRONO, "negated", "()Ljava/time/chrono/ChronoPeriod;") => Self::ChronoNegate,
        (DATE, "until", "(Ljava/time/chrono/ChronoLocalDate;)Ljava/time/Period;" | CHRONO_UNTIL) => Self::Until(descriptor==CHRONO_UNTIL),
        (MINGUO | THAI | JAPANESE | HIJRAH, "plus" | "minus", CHRONO_DATE_AMOUNT | TEMPORAL_AMOUNT) => Self::Adjust(name=="minus",true),
        (MINGUO, "plus" | "minus", "(Ljava/time/temporal/TemporalAmount;)Ljava/time/chrono/MinguoDate;") => Self::Adjust(name=="minus",false),
        (HIJRAH, "plus" | "minus", "(Ljava/time/temporal/TemporalAmount;)Ljava/time/chrono/HijrahDate;") => Self::Adjust(name=="minus",false),
        (JAPANESE, "plus" | "minus", "(Ljava/time/temporal/TemporalAmount;)Ljava/time/chrono/JapaneseDate;") => Self::Adjust(name=="minus",false),
        (THAI, "plus" | "minus", "(Ljava/time/temporal/TemporalAmount;)Ljava/time/chrono/ThaiBuddhistDate;") => Self::Adjust(name=="minus",false),
        (CHRONO_DATE, "plus" | "minus", CHRONO_DATE_AMOUNT | TEMPORAL_AMOUNT) => Self::Adjust(name=="minus",descriptor==TEMPORAL_AMOUNT),
        (Builtin::ChronoLocalDateTime, "plus" | "minus", CHRONO_TIME_AMOUNT | TEMPORAL_AMOUNT) => Self::Adjust(name=="minus",descriptor==TEMPORAL_AMOUNT),
        (YEAR | YEAR_MONTH, "plus" | "minus", TEMPORAL_AMOUNT) => Self::Adjust(name=="minus", true),
        (YEAR, "plus" | "minus", "(Ljava/time/temporal/TemporalAmount;)Ljava/time/Year;") => Self::Adjust(name=="minus", false),
        (YEAR_MONTH, "plus" | "minus", "(Ljava/time/temporal/TemporalAmount;)Ljava/time/YearMonth;") => Self::Adjust(name=="minus", false),
        (DATE, "plus" | "minus", DATE_AMOUNT | CHRONO_DATE_AMOUNT | TEMPORAL_AMOUNT) => Self::Adjust(name=="minus",descriptor!=DATE_AMOUNT),
        (Builtin::LocalDateTime, "plus" | "minus", DATE_TIME_AMOUNT | CHRONO_TIME_AMOUNT | TEMPORAL_AMOUNT) => Self::Adjust(name=="minus",descriptor!=DATE_TIME_AMOUNT),
        (Builtin::LocalTime, "plus" | "minus", TIME_AMOUNT | TEMPORAL_AMOUNT) => Self::Adjust(name=="minus",descriptor!=TIME_AMOUNT),
        (Builtin::Period, "parse", "(Ljava/lang/CharSequence;)Ljava/time/Period;") => Self::Parse,
        (Builtin::Period, "of", OF) => Self::Of,
        (Builtin::Period, "ofYears", SCALAR) => Self::Unit(YEARS),
        (Builtin::Period, "ofMonths", SCALAR) => Self::Unit(MONTHS),
        (Builtin::Period, "ofDays", SCALAR) => Self::Unit(DAYS),
        (Builtin::Period, "ofWeeks", SCALAR) => Self::Weeks,
        (Builtin::Period, "between", "(Ljava/time/LocalDate;Ljava/time/LocalDate;)Ljava/time/Period;") => Self::Between,
        (Builtin::Period, "getYears", "()I") => Self::Get(YEARS),
        (Builtin::Period, "getMonths", "()I") => Self::Get(MONTHS),
        (Builtin::Period, "getDays", "()I") => Self::Get(DAYS),
        (Builtin::Period | CUSTOM, "get", "(Ljava/time/temporal/TemporalUnit;)J") => Self::GetUnit,
        (Builtin::Period | CUSTOM, "getUnits", "()Ljava/util/List;") => Self::Units,
        (Builtin::Period, "toTotalMonths", "()J") => Self::Months,
        (Builtin::Period | CUSTOM, "isZero", "()Z") => Self::Zero,
        (Builtin::Period | CUSTOM, "isNegative", "()Z") => Self::Negative,
        (Builtin::Period, "withYears", SCALAR) => Self::With(YEARS),
        (Builtin::Period, "withMonths", SCALAR) => Self::With(MONTHS),
        (Builtin::Period, "withDays", SCALAR) => Self::With(DAYS),
        (Builtin::Period, "plusYears" | "minusYears", SHIFT) => Self::Shift(YEARS, name == "minusYears"),
        (Builtin::Period, "plusMonths" | "minusMonths", SHIFT) => Self::Shift(MONTHS, name == "minusMonths"),
        (Builtin::Period, "plusDays" | "minusDays", SHIFT) => Self::Shift(DAYS, name == "minusDays"),
        (Builtin::Period, "multipliedBy", SCALAR) => Self::Multiply(false),
        (Builtin::Period, "negated", RESULT) => Self::Multiply(true),
        (Builtin::Period, "normalized", RESULT) => Self::Normalize,
        (Builtin::Period | CUSTOM, "equals", "(Ljava/lang/Object;)Z") => Self::Equals(class == CUSTOM),
        (Builtin::Period | CUSTOM, "hashCode", "()I") => Self::Hash(class == CUSTOM),
        (Builtin::Period | CUSTOM, "toString", "()Ljava/lang/String;") => Self::Text(class == CUSTOM),
    }

    pub(super) fn access(self) -> u16 {
        PUBLIC
            | if matches!(
                self,
                Self::From
                    | Self::ChronoBetween
                    | Self::Parse
                    | Self::Of
                    | Self::Unit(_)
                    | Self::Weeks
                    | Self::Between
            ) {
                STATIC
            } else if matches!(
                self,
                Self::Bridge(..) | Self::Until(true) | Self::Adjust(_, true)
            ) {
                BRIDGE | SYNTHETIC
            } else {
                0
            }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        let mut locals = Vec::new();
        match self {
            Self::Custom(op) => locals = calendar::emit(op, class, linker, &mut code)?,
            Self::From | Self::ChronoSign(_) => {
                locals = amount::read(self, class, linker, &mut code)?
            }
            Self::Combine(subtract) => amount::combine(class, subtract, linker, &mut code)?,
            Self::Chronology => zoned_date_time::iso(linker, &mut code),
            Self::Apply(subtract) => locals = amount::apply(class, subtract, linker, &mut code)?,
            Self::Bridge(name, descriptor, argument) => {
                code.push(W::LocalGet(0));
                if argument {
                    code.push(W::LocalGet(1));
                }
                code.push(W::Call(virtual_call(
                    Builtin::Period,
                    name,
                    descriptor,
                    linker,
                )?));
            }
            Self::ChronoNegate => code.extend([
                W::LocalGet(0),
                W::I32Const(-1),
                W::Call(virtual_call(
                    CHRONO,
                    "multipliedBy",
                    "(I)Ljava/time/chrono/ChronoPeriod;",
                    linker,
                )?),
            ]),
            Self::ChronoBetween => {
                amount::nonnull(0, "startDateInclusive", linker, &mut code);
                amount::nonnull(1, "endDateExclusive", linker, &mut code);
                code.extend([
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::Call(virtual_call(CHRONO_DATE, "until", CHRONO_UNTIL, linker)?),
                ]);
            }
            Self::Until(_) => {
                code.extend([
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::Call(static_call(
                        class,
                        DATE,
                        "from",
                        "(Ljava/time/temporal/TemporalAccessor;)Ljava/time/LocalDate;",
                        linker,
                    )?),
                    W::Call(static_call(
                        class,
                        Builtin::Period,
                        "between",
                        "(Ljava/time/LocalDate;Ljava/time/LocalDate;)Ljava/time/Period;",
                        linker,
                    )?),
                ]);
            }
            Self::Adjust(subtract, _) => {
                code.extend([
                    W::LocalGet(1),
                    W::LocalGet(0),
                    W::Call(virtual_call(
                        AMOUNT,
                        if subtract { "subtractFrom" } else { "addTo" },
                        APPLY,
                        linker,
                    )?),
                ]);
                if linker.classes.builtin(class) == Some(Builtin::ChronoLocalDateTime) {
                    zoned_date_time::validate_local_adjustment(1, linker, &mut code)?;
                } else {
                    linker.checked_cast(class, 1, &mut code);
                }
            }
            Self::Parse => {
                locals.extend([ValType::I32; 5]);
                locals.push(PAYLOAD);
                parse(class, linker, &mut code)?;
            }
            Self::Of => {
                let zero = linker.object_constant(Builtin::Period, "ZERO");
                code.extend([
                    W::LocalGet(YEARS),
                    W::LocalGet(MONTHS),
                    W::I32Or,
                    W::LocalGet(DAYS),
                    W::I32Or,
                    W::I32Eqz,
                    W::If(BlockType::Result(PAYLOAD)),
                    W::Call(linker.initialize(zero.owner)),
                    W::GlobalGet(zero.index),
                    W::Else,
                    W::LocalGet(YEARS),
                    W::LocalGet(MONTHS),
                    W::LocalGet(DAYS),
                    W::StructNew(linker.builtin_instance(Builtin::Period)),
                    W::End,
                ]);
            }
            Self::Unit(selected) => {
                code.extend((0..3).map(|slot| {
                    if slot == selected {
                        W::LocalGet(0)
                    } else {
                        W::I32Const(0)
                    }
                }));
                create(class, linker, &mut code)?;
            }
            Self::Weeks => {
                code.extend([
                    W::I32Const(0),
                    W::I32Const(0),
                    W::LocalGet(0),
                    W::I32Const(7),
                ]);
                code.push(W::Call(static_call(
                    class,
                    MATH,
                    "multiplyExact",
                    "(II)I",
                    linker,
                )?));
                create(class, linker, &mut code)?;
            }
            Self::Between => {
                let epoch = virtual_call(DATE, "toEpochDay", "()J", linker)?;
                code.extend([
                    W::LocalGet(0),
                    W::Call(epoch),
                    W::LocalGet(1),
                    W::Call(epoch),
                    W::Call(linker.import(Import::PeriodBetween)),
                ]);
                create(class, linker, &mut code)?;
            }
            Self::Get(slot) => field(class, slot, 0, &mut code),
            Self::GetUnit => {
                get_unit(class, linker, &mut code)?;
                locals.push(PAYLOAD);
            }
            Self::Units => units(&UNIT_NAMES, linker, &mut code)?,
            Self::Months => total_months(class, &mut code),
            Self::Zero | Self::Negative => {
                components_or(class, &mut code);
                if matches!(self, Self::Zero) {
                    code.push(W::I32Eqz);
                } else {
                    code.extend([W::I32Const(0), W::I32LtS]);
                }
            }
            Self::With(selected) => {
                field(class, selected, 0, &mut code);
                code.extend([W::LocalGet(1), W::I32Eq]);
                return_this_if(&mut code);
                replace(class, selected, 1, linker, &mut code)?;
            }
            Self::Shift(selected, subtract) => {
                code.extend([W::LocalGet(1), W::I64Eqz]);
                return_this_if(&mut code);
                field(class, selected, 0, &mut code);
                code.push(W::I64ExtendI32S);
                if subtract {
                    code.extend([
                        W::LocalGet(1),
                        W::I64Const(i64::MIN),
                        W::I64Eq,
                        W::If(BlockType::Result(ValType::I64)),
                        W::I64Const(i64::MAX),
                        W::Else,
                        W::I64Const(0),
                        W::LocalGet(1),
                        W::I64Sub,
                        W::End,
                    ]);
                } else {
                    code.push(W::LocalGet(1));
                }
                code.extend([
                    W::Call(static_call(class, MATH, "addExact", "(JJ)J", linker)?),
                    W::Call(static_call(class, MATH, "toIntExact", "(J)I", linker)?),
                    W::LocalSet(2),
                ]);
                replace(class, selected, 2, linker, &mut code)?;
                locals.push(ValType::I32);
            }
            Self::Multiply(negated) => {
                components_or(class, &mut code);
                code.push(W::I32Eqz);
                if !negated {
                    code.extend([W::LocalGet(1), W::I32Const(1), W::I32Eq, W::I32Or]);
                }
                return_this_if(&mut code);
                let mul = static_call(class, MATH, "multiplyExact", "(II)I", linker)?;
                for slot in [YEARS, MONTHS, DAYS] {
                    field(class, slot, 0, &mut code);
                    code.extend([
                        if negated {
                            W::I32Const(-1)
                        } else {
                            W::LocalGet(1)
                        },
                        W::Call(mul),
                    ]);
                }
                create(class, linker, &mut code)?;
            }
            Self::Normalize => {
                total_months(class, &mut code);
                code.extend([
                    W::LocalTee(1),
                    W::I64Const(12),
                    W::I64DivS,
                    W::Call(static_call(class, MATH, "toIntExact", "(J)I", linker)?),
                    W::LocalSet(2),
                    W::LocalGet(1),
                    W::I64Const(12),
                    W::I64RemS,
                    W::I32WrapI64,
                    W::LocalSet(3),
                ]);
                field(class, YEARS, 0, &mut code);
                code.extend([W::LocalGet(2), W::I32Eq]);
                field(class, MONTHS, 0, &mut code);
                code.extend([W::LocalGet(3), W::I32Eq, W::I32And]);
                return_this_if(&mut code);
                code.extend([W::LocalGet(2), W::LocalGet(3)]);
                field(class, DAYS, 0, &mut code);
                create(class, linker, &mut code)?;
                locals.extend([ValType::I64, ValType::I32, ValType::I32]);
            }
            Self::Equals(custom) => {
                code.extend([
                    W::LocalGet(1),
                    W::RefTestNonNull(HeapType::Concrete(class)),
                    W::If(BlockType::Result(ValType::I32)),
                    W::I32Const(1),
                ]);
                for slot in [YEARS, MONTHS, DAYS] {
                    field(class, slot, 0, &mut code);
                    field(class, slot, 1, &mut code);
                    code.extend([W::I32Eq, W::I32And]);
                }
                if custom {
                    code.extend([W::If(BlockType::Result(ValType::I32))]);
                    field(class, CALENDAR, 0, &mut code);
                    field(class, CALENDAR, 1, &mut code);
                    code.extend([
                        W::Call(virtual_call(
                            Builtin::Object,
                            "equals",
                            "(Ljava/lang/Object;)Z",
                            linker,
                        )?),
                        W::Else,
                        W::I32Const(0),
                        W::End,
                    ]);
                }
                code.extend([W::Else, W::I32Const(0), W::End]);
            }
            Self::Hash(custom) => {
                field(class, YEARS, 0, &mut code);
                for (slot, shift) in [(MONTHS, 8), (DAYS, 16)] {
                    field(class, slot, 0, &mut code);
                    code.extend([W::I32Const(shift), W::I32Rotl, W::I32Add]);
                }
                if custom {
                    field(class, CALENDAR, 0, &mut code);
                    code.extend([
                        W::Call(virtual_call(Builtin::Object, "hashCode", "()I", linker)?),
                        W::I32Xor,
                    ]);
                }
            }
            Self::Text(custom) => {
                if custom {
                    field(class, CALENDAR, 0, &mut code);
                    code.extend([
                        W::Call(virtual_call(
                            Builtin::Object,
                            "toString",
                            "()Ljava/lang/String;",
                            linker,
                        )?),
                        W::Call(word(" ", linker)),
                    ]);
                }
                period_text(class, linker, &mut code)?;
                if custom {
                    code.push(W::Call(linker.concatenate_strings(3)));
                }
            }
        }
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}

fn parse<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    use super::{link::NULL_REF, standard, temporal};
    temporal::string_from_sequence(0, linker, code)?;
    code.push(W::LocalSet(0));
    code.extend(standard::text(
        0,
        linker.runtime_string(),
        linker.classes.load("[C")?,
    ));
    code.push(W::Call(linker.import(Import::PeriodParse)));
    code.extend((1..=5).rev().map(W::LocalSet));
    code.extend([W::LocalGet(5), W::If(BlockType::Empty)]);
    for (status, kind) in [
        (2, Builtin::NumberFormatException),
        (3, Builtin::ArithmeticException),
    ] {
        code.extend([
            W::LocalGet(5),
            W::I32Const(status),
            W::I32Eq,
            W::If(BlockType::Empty),
        ]);
        code.extend(exceptions::new_throwable(
            linker.exception(kind),
            W::RefNull(NULL_REF),
            W::RefNull(NULL_REF),
            false,
        ));
        code.extend([W::LocalSet(6), W::End]);
    }
    temporal::throw_parse_error(
        linker.exception(Builtin::DateTimeParseException),
        W::Call(word("Text cannot be parsed to a Period", linker)),
        W::LocalGet(0),
        W::I32Const(0),
        W::LocalGet(6),
        code,
    );
    code.extend([
        W::End,
        W::LocalGet(1),
        W::LocalGet(2),
        W::LocalGet(4),
        W::LocalGet(3),
        W::I32Const(7),
        W::Call(static_call(class, MATH, "multiplyExact", "(II)I", linker)?),
        W::Call(static_call(class, MATH, "addExact", "(II)I", linker)?),
    ]);
    create(class, linker, code)
}

fn create<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.push(W::Call(static_call(
        class,
        Builtin::Period,
        "of",
        OF,
        linker,
    )?));
    Ok(())
}

const UNIT_NAMES: [&str; 3] = ["YEARS", "MONTHS", "DAYS"];

fn get_unit<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    for (slot, name) in UNIT_NAMES.into_iter().enumerate() {
        let unit = linker.object_constant(Builtin::ChronoUnit, name);
        code.extend([
            W::Call(linker.initialize(unit.owner)),
            W::LocalGet(1),
            W::GlobalGet(unit.index),
            W::RefEq,
            W::If(BlockType::Empty),
        ]);
        field(class, slot as u32, 0, code);
        code.extend([W::I64ExtendI32S, W::Return, W::End]);
    }
    code.push(W::Call(word("Unsupported unit: ", linker)));
    object_string(1, linker, code)?;
    code.extend([W::Call(linker.concatenate_strings(2)), W::LocalSet(2)]);
    let error = linker.exception(Builtin::ZonedDateTime(
        super::zoned_date_time::Class::UnsupportedField,
    ));
    exceptions::throw_new_with_message(error, W::LocalGet(2), code);
    Ok(())
}

pub(super) fn units<R: Read + Seek>(
    names: &[&'static str],
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let list = linker.builtin_instance(Builtin::Collections(collections::Class::ImmutableList));
    // Period and Duration expose different immutable lists.
    let key = format!("java/time/units/{}", names.join("/"));
    let cache = linker.builtin_global(&key, Value::Ref(list));
    code.extend([W::GlobalGet(cache), W::RefIsNull, W::If(BlockType::Empty)]);
    collections::snapshot_list(linker, code, |linker, code| {
        for &name in names {
            let unit = linker.object_constant(Builtin::ChronoUnit, name);
            code.extend([
                W::Call(linker.initialize(unit.owner)),
                W::GlobalGet(unit.index),
            ]);
        }
        code.push(W::ArrayNewFixed {
            array_type_index: linker.classes.load("[Ljava/lang/Object;")?,
            array_size: names.len() as u32,
        });
        Ok(())
    })?;
    code.extend([W::GlobalSet(cache), W::End, W::GlobalGet(cache)]);
    Ok(())
}

fn components_or(class: u32, code: &mut Vec<W<'static>>) {
    field(class, YEARS, 0, code);
    for slot in [MONTHS, DAYS] {
        field(class, slot, 0, code);
        code.push(W::I32Or);
    }
}

fn total_months(class: u32, code: &mut Vec<W<'static>>) {
    field(class, YEARS, 0, code);
    code.extend([W::I64ExtendI32S, W::I64Const(12), W::I64Mul]);
    field(class, MONTHS, 0, code);
    code.extend([W::I64ExtendI32S, W::I64Add]);
}

fn return_this_if(code: &mut Vec<W<'static>>) {
    code.extend([W::If(BlockType::Empty), W::LocalGet(0), W::Return, W::End]);
}

fn replace<R: Read + Seek>(
    class: u32,
    selected: u32,
    value: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    for slot in [YEARS, MONTHS, DAYS] {
        if slot == selected {
            code.push(W::LocalGet(value));
        } else {
            field(class, slot, 0, code);
        }
    }
    create(class, linker, code)
}

fn period_text<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    components_or(class, code);
    code.extend([
        W::I32Eqz,
        W::If(BlockType::Result(PAYLOAD)),
        W::Call(word("P0D", linker)),
        W::Else,
    ]);
    let decimal = static_call(
        class,
        Builtin::Wrapper(Primitive::Int),
        "toString",
        "(I)Ljava/lang/String;",
        linker,
    )?;
    let join = linker.concatenate_strings(2);
    code.push(W::Call(word("P", linker)));
    for (slot, unit) in [(YEARS, "Y"), (MONTHS, "M"), (DAYS, "D")] {
        field(class, slot, 0, code);
        code.extend([
            W::I32Eqz,
            W::If(BlockType::Result(PAYLOAD)),
            W::Call(word("", linker)),
            W::Else,
        ]);
        field(class, slot, 0, code);
        code.extend([
            W::Call(decimal),
            W::Call(word(unit, linker)),
            W::Call(join),
            W::End,
        ]);
    }
    code.extend([W::Call(linker.concatenate_strings(4)), W::End]);
    Ok(())
}
