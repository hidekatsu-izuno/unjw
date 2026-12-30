mod calendar;

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, HeapType, Instruction as W, ValType};

use crate::{
    java::classfile::{BRIDGE, PUBLIC, SYNTHETIC},
    wasm::archive_runtime::{Import, chrono as abi},
};

use super::{
    ADJUST_INTO, BETWEEN, Builtin, FIELD, FIELD_ARG, FIELD_RANGE, GET_FROM, GET_LONG,
    RANGE_CHECK_INT, UNIT, UNIT_ARG,
};
use crate::wasm::bytecode::{
    Body,
    documents::{field, nonnull, virtual_call},
    exceptions::{PAYLOAD, throw_new_with_message},
    instant::static_call,
    link::Linker,
    local_date, zoned_date_time,
};

const YEAR: Builtin = Builtin::LocalDate(local_date::Class::Year);
pub(in crate::wasm::bytecode) const MINGUO: Builtin =
    Builtin::LocalDate(local_date::Class::MinguoDate);
pub(in crate::wasm::bytecode) const HIJRAH: Builtin =
    Builtin::LocalDate(local_date::Class::HijrahDate);
pub(in crate::wasm::bytecode) const JAPANESE: Builtin =
    Builtin::LocalDate(local_date::Class::JapaneseDate);
pub(in crate::wasm::bytecode) const THAI: Builtin =
    Builtin::LocalDate(local_date::Class::ThaiBuddhistDate);
const YEAR_MONTH: Builtin = Builtin::LocalDate(local_date::Class::YearMonth);
const MONTH_DAY: Builtin = Builtin::LocalDate(local_date::Class::MonthDay);
const DATE: Builtin = Builtin::LocalDate(local_date::Class::Date);
const CHRONO_DATE: Builtin = Builtin::LocalDate(local_date::Class::Chrono);
const STAMP: Builtin = Builtin::LocalDate(local_date::Class::ChronoStamp);
use Builtin::{ChronoLocalDateTime, LocalDateTime, LocalTime};
type Class = Builtin;

const FIELD_INT: &str = "(Ljava/time/temporal/TemporalField;)I";
const TIME_WITH: &str = "(Ljava/time/temporal/TemporalField;J)Ljava/time/LocalTime;";
const DATE_WITH: &str = "(Ljava/time/temporal/TemporalField;J)Ljava/time/LocalDate;";
const DATE_TIME_WITH: &str = "(Ljava/time/temporal/TemporalField;J)Ljava/time/LocalDateTime;";
const CHRONO_DATE_WITH: &str =
    "(Ljava/time/temporal/TemporalField;J)Ljava/time/chrono/ChronoLocalDate;";
const CHRONO_DATE_TIME_WITH: &str =
    "(Ljava/time/temporal/TemporalField;J)Ljava/time/chrono/ChronoLocalDateTime;";
const TIME_ADD: &str = "(JLjava/time/temporal/TemporalUnit;)Ljava/time/LocalTime;";
const DATE_ADD: &str = "(JLjava/time/temporal/TemporalUnit;)Ljava/time/LocalDate;";
const DATE_TIME_ADD: &str = "(JLjava/time/temporal/TemporalUnit;)Ljava/time/LocalDateTime;";
const CHRONO_DATE_ADD: &str =
    "(JLjava/time/temporal/TemporalUnit;)Ljava/time/chrono/ChronoLocalDate;";
const CHRONO_DATE_TIME_ADD: &str =
    "(JLjava/time/temporal/TemporalUnit;)Ljava/time/chrono/ChronoLocalDateTime;";

const STAMP_ADD: &str =
    "(JLjava/time/temporal/TemporalUnit;)Ljava/time/chrono/ChronoLocalDateTimeImpl;";
const STAMP_WITH: &str =
    "(Ljava/time/temporal/TemporalField;J)Ljava/time/chrono/ChronoLocalDateTimeImpl;";
use super::{PLUS, UNTIL, WITH};

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Supported(bool),
    Get(bool),
    Range,
    With(bool),
    Plus(bool, bool),
    Until,
}

impl Method {
    runtime_methods! {
        [pub(in crate::wasm::bytecode) fn] class, name, descriptor => Self;
        (MINGUO | THAI | JAPANESE | HIJRAH, "with", WITH | CHRONO_DATE_WITH) => Self::With(true),
        (MINGUO | THAI | JAPANESE | HIJRAH, "plus" | "minus", PLUS | CHRONO_DATE_ADD) => Self::Plus(name == "minus", true),
        (MINGUO, "with", "(Ljava/time/temporal/TemporalField;J)Ljava/time/chrono/MinguoDate;") => Self::With(false),
        (HIJRAH, "with", "(Ljava/time/temporal/TemporalField;J)Ljava/time/chrono/HijrahDate;") => Self::With(false),
        (JAPANESE, "with", "(Ljava/time/temporal/TemporalField;J)Ljava/time/chrono/JapaneseDate;") => Self::With(false),
        (THAI, "with", "(Ljava/time/temporal/TemporalField;J)Ljava/time/chrono/ThaiBuddhistDate;") => Self::With(false),
        (MINGUO, "plus" | "minus", "(JLjava/time/temporal/TemporalUnit;)Ljava/time/chrono/MinguoDate;") => Self::Plus(name == "minus", false),
        (HIJRAH, "plus" | "minus", "(JLjava/time/temporal/TemporalUnit;)Ljava/time/chrono/HijrahDate;") => Self::Plus(name == "minus", false),
        (JAPANESE, "plus" | "minus", "(JLjava/time/temporal/TemporalUnit;)Ljava/time/chrono/JapaneseDate;") => Self::Plus(name == "minus", false),
        (THAI, "plus" | "minus", "(JLjava/time/temporal/TemporalUnit;)Ljava/time/chrono/ThaiBuddhistDate;") => Self::Plus(name == "minus", false),
        (MINGUO | THAI | JAPANESE | HIJRAH | YEAR | YEAR_MONTH, "until", UNTIL) => Self::Until,
        (YEAR | YEAR_MONTH, "with", WITH) => Self::With(true),
        (YEAR, "with", "(Ljava/time/temporal/TemporalField;J)Ljava/time/Year;") => Self::With(false),
        (YEAR_MONTH, "with", "(Ljava/time/temporal/TemporalField;J)Ljava/time/YearMonth;") => Self::With(false),
        (YEAR | YEAR_MONTH, "plus" | "minus", PLUS) => Self::Plus(name == "minus", true),
        (YEAR, "plus" | "minus", "(JLjava/time/temporal/TemporalUnit;)Ljava/time/Year;") => Self::Plus(name == "minus", false),
        (YEAR_MONTH, "plus" | "minus", "(JLjava/time/temporal/TemporalUnit;)Ljava/time/YearMonth;") => Self::Plus(name == "minus", false),
        (YEAR | YEAR_MONTH, "isSupported", UNIT_ARG) => Self::Supported(true),
        (JAPANESE | YEAR | YEAR_MONTH | MONTH_DAY, "isSupported", FIELD_ARG) => Self::Supported(false),
        (YEAR | YEAR_MONTH | MONTH_DAY, "get", FIELD_INT) => Self::Get(true),
        (YEAR | YEAR_MONTH | MONTH_DAY | MINGUO | THAI | JAPANESE | HIJRAH, "getLong", GET_LONG) => Self::Get(false),
        (YEAR | YEAR_MONTH | MONTH_DAY | MINGUO | THAI | JAPANESE | HIJRAH, "range", FIELD_RANGE) => Self::Range,
        (ChronoLocalDateTime, "isSupported", FIELD_ARG | UNIT_ARG) => Self::Supported(descriptor == UNIT_ARG),
        (CHRONO_DATE | ChronoLocalDateTime | STAMP, "with", WITH) => Self::With(true),
        (CHRONO_DATE, "with", CHRONO_DATE_WITH) => Self::With(false),
        (ChronoLocalDateTime, "with", CHRONO_DATE_TIME_WITH) => Self::With(false),
        (STAMP, "with", CHRONO_DATE_TIME_WITH | STAMP_WITH) => Self::With(descriptor != STAMP_WITH),
        (CHRONO_DATE | ChronoLocalDateTime, "plus" | "minus", PLUS) => Self::Plus(name == "minus", true),
        (CHRONO_DATE, "plus" | "minus", CHRONO_DATE_ADD) => Self::Plus(name == "minus", false),
        (ChronoLocalDateTime, "plus" | "minus", CHRONO_DATE_TIME_ADD) => Self::Plus(name == "minus", false),
        (STAMP, "plus", PLUS | CHRONO_DATE_TIME_ADD | STAMP_ADD) => Self::Plus(false, descriptor != STAMP_ADD),
        (STAMP, "isSupported", FIELD_ARG) => Self::Supported(false),
        (DATE | CHRONO_DATE | LocalTime | LocalDateTime, "isSupported", FIELD_ARG | UNIT_ARG) => Self::Supported(descriptor == UNIT_ARG),
        (DATE | LocalTime | LocalDateTime, "get", FIELD_INT) => Self::Get(true),
        (DATE | LocalTime | LocalDateTime, "getLong", GET_LONG) => Self::Get(false),
        (DATE | LocalTime | LocalDateTime, "range", FIELD_RANGE) => Self::Range,
        (DATE | LocalTime | LocalDateTime, "with", WITH) => Self::With(true),
        (DATE, "with", DATE_WITH | CHRONO_DATE_WITH) => Self::With(descriptor != DATE_WITH),
        (LocalTime, "with", TIME_WITH) => Self::With(false),
        (LocalDateTime, "with", DATE_TIME_WITH | CHRONO_DATE_TIME_WITH) => Self::With(descriptor != DATE_TIME_WITH),
        (DATE | LocalTime | LocalDateTime, "plus" | "minus", PLUS) => Self::Plus(name == "minus", true),
        (DATE, "plus" | "minus", DATE_ADD | CHRONO_DATE_ADD) => Self::Plus(name == "minus", descriptor != DATE_ADD),
        (LocalTime, "plus" | "minus", TIME_ADD) => Self::Plus(name == "minus", false),
        (LocalDateTime, "plus" | "minus", DATE_TIME_ADD | CHRONO_DATE_TIME_ADD) => Self::Plus(name == "minus", descriptor != DATE_TIME_ADD),
        (DATE | LocalTime | LocalDateTime | STAMP | CHRONO_DATE, "until", UNTIL) => Self::Until,
    }

    pub(in crate::wasm::bytecode) fn signatures(
        builtin: Builtin,
    ) -> impl Iterator<Item = (&'static str, &'static str)> {
        Self::operation_signatures(builtin)
    }

    fn is_abstract(self, owner: Builtin) -> bool {
        owner == CHRONO_DATE && matches!(self, Self::Until)
            || owner == ChronoLocalDateTime
                && matches!(
                    self,
                    Self::With(false) | Self::Plus(false, false) | Self::Supported(false)
                )
    }

    pub(in crate::wasm::bytecode) fn access(self, owner: Builtin) -> u16 {
        if self.is_abstract(owner) {
            return PUBLIC | crate::java::classfile::ABSTRACT;
        }
        PUBLIC
            | if matches!(self, Self::With(true) | Self::Plus(_, true)) {
                BRIDGE | SYNTHETIC
            } else {
                0
            }
    }

    fn selector(self) -> u32 {
        if matches!(self, Self::Plus(_, _) | Self::Until) {
            2
        } else {
            1
        }
    }

    fn unit(self) -> bool {
        matches!(self, Self::Supported(true) | Self::Plus(_, _) | Self::Until)
    }

    fn operation_arg(self) -> i32 {
        match self {
            Self::Get(_) => abi::FIELD_GET,
            Self::Range => abi::FIELD_RANGE,
            Self::With(_) => abi::FIELD_WITH,
            Self::Plus(false, _) => abi::UNIT_PLUS,
            Self::Plus(true, _) => abi::UNIT_MINUS,
            Self::Until => abi::UNIT_UNTIL,
            Self::Supported(_) => unreachable!(),
        }
    }
}

fn coordinates<R: Read + Seek>(
    builtin: Builtin,
    this: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let class = linker.classes.load_builtin(builtin);
    for (part, index) in [(DATE, 0), (LocalTime, 1)] {
        if builtin == part
            || (part == DATE
                && matches!(
                    builtin,
                    YEAR | YEAR_MONTH | MONTH_DAY | MINGUO | THAI | JAPANESE | HIJRAH
                ))
        {
            field(class, 0, this, code);
        } else if builtin == LocalDateTime {
            let type_index = linker.classes.load_builtin(part);
            field(class, index, this, code);
            code.extend([
                W::RefCastNonNull(HeapType::Concrete(type_index)),
                W::StructGet {
                    struct_type_index: type_index,
                    field_index: 0,
                },
            ]);
        } else {
            code.push(W::I64Const(abi::ABSENT));
        }
    }
}

fn from<R: Read + Seek>(builtin: Builtin, linker: &mut Linker<R>) -> Result<u32> {
    let descriptor = match builtin {
        YEAR => "(Ljava/time/temporal/TemporalAccessor;)Ljava/time/Year;",
        MINGUO => "(Ljava/time/temporal/TemporalAccessor;)Ljava/time/chrono/MinguoDate;",
        HIJRAH => "(Ljava/time/temporal/TemporalAccessor;)Ljava/time/chrono/HijrahDate;",
        JAPANESE => "(Ljava/time/temporal/TemporalAccessor;)Ljava/time/chrono/JapaneseDate;",
        THAI => "(Ljava/time/temporal/TemporalAccessor;)Ljava/time/chrono/ThaiBuddhistDate;",
        YEAR_MONTH => "(Ljava/time/temporal/TemporalAccessor;)Ljava/time/YearMonth;",
        DATE => "(Ljava/time/temporal/TemporalAccessor;)Ljava/time/LocalDate;",
        LocalTime => "(Ljava/time/temporal/TemporalAccessor;)Ljava/time/LocalTime;",
        _ => "(Ljava/time/temporal/TemporalAccessor;)Ljava/time/LocalDateTime;",
    };
    let caller = linker.classes.load_builtin(builtin);
    static_call(caller, builtin, "from", descriptor, linker)
}

fn local_result<R: Read + Seek>(
    builtin: Builtin,
    method: Method,
    start: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    use crate::wasm::bytecode::local_time;
    use abi::Field;
    let class = linker.builtin_instance(builtin);
    if !matches!(builtin, LocalDateTime | LocalTime) {
        code.extend([W::LocalGet(start), W::StructNew(class)]);
        return Ok(());
    }

    // ChronoOp validates the unit/field first. Preserve the original date
    // and time independently, then reuse the pair if neither changed.
    let same_date = start + 4; // status is no longer needed after validation
    for (slot, part) in [(0, DATE), (1, LocalTime)] {
        if builtin == LocalTime && part == DATE {
            continue;
        }
        let ty = linker.builtin_instance(part);
        if builtin == LocalDateTime {
            field(class, slot, 0, code);
            code.extend([
                W::RefCastNonNull(HeapType::Concrete(ty)),
                W::StructGet { struct_type_index: ty, field_index: 0 },
            ]);
        } else {
            field(class, 0, 0, code);
        }
        code.extend([W::LocalGet(start + slot), W::I64Eq]);
        if matches!(method, Method::With(_)) {
            // These fields invoke factories even for the current value.
            let factories: &[Field] = if part == DATE {
                &[Field::EpochDay]
            } else {
                &[Field::NanoOfDay, Field::MicroOfDay, Field::MilliOfDay]
            };
            for &key in factories {
                field(linker.classes.load_builtin(Builtin::ChronoField), 1, method.selector(), code);
                code.extend([W::I32Const(key as i32), W::I32Ne, W::I32And]);
            }
        }
        if part == DATE {
            code.push(W::LocalTee(same_date));
        }
        code.push(W::If(BlockType::Result(PAYLOAD)));
        if builtin == LocalTime {
            code.push(W::LocalGet(0));
        } else {
            if part == LocalTime {
                code.extend([
                    W::LocalGet(same_date), W::If(BlockType::Empty),
                    W::LocalGet(0), W::Return, W::End,
                ]);
            }
            field(class, slot, 0, code);
        }
        code.extend([W::Else, W::LocalGet(start + slot)]);
        code.push(if part == DATE {
            W::StructNew(ty)
        } else {
            W::Call(local_time::of_nanos(linker)?)
        });
        code.push(W::End);
    }
    if builtin == LocalDateTime {
        code.push(W::StructNew(class));
    }
    Ok(())
}

pub(in crate::wasm::bytecode) fn custom<R: Read + Seek>(
    method: Method,
    selector: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let owner = if method.unit() { UNIT } else { FIELD };
    let (name, descriptor, last) = match method {
        Method::Supported(true) => ("isSupportedBy", "(Ljava/time/temporal/Temporal;)Z", None),
        Method::Supported(false) => (
            "isSupportedBy",
            "(Ljava/time/temporal/TemporalAccessor;)Z",
            None,
        ),
        Method::Get(_) => ("getFrom", GET_FROM, None),
        Method::Range => (
            "rangeRefinedBy",
            "(Ljava/time/temporal/TemporalAccessor;)Ljava/time/temporal/ValueRange;",
            None,
        ),
        Method::With(_) => ("adjustInto", ADJUST_INTO, Some(W::LocalGet(2))),
        Method::Plus(false, _) => ("addTo", ADJUST_INTO, Some(W::LocalGet(1))),
        Method::Until => ("between", BETWEEN, Some(W::LocalGet(1))),
        Method::Plus(true, _) => {
            // Delegate both additions for Long.MIN_VALUE to plus so the
            // intermediate result also undergoes the concrete type check.
            let plus = virtual_call(
                Builtin::Temporal(super::temporal::Class::Temporal),
                "plus",
                PLUS,
                linker,
            )?;
            super::temporal::subtract_unit(plus, code);
            return Ok(());
        }
    };
    if matches!(method, Method::Get(true)) {
        code.extend([
            W::LocalGet(1),
            W::LocalGet(0),
            W::Call(virtual_call(
                FIELD,
                "rangeRefinedBy",
                "(Ljava/time/temporal/TemporalAccessor;)Ljava/time/temporal/ValueRange;",
                linker,
            )?),
        ]);
    }
    code.extend([W::LocalGet(selector), W::LocalGet(0)]);
    code.extend(last);
    code.push(W::Call(virtual_call(owner, name, descriptor, linker)?));
    if matches!(method, Method::Get(true)) {
        code.extend([
            W::LocalGet(1),
            W::Call(virtual_call(
                Builtin::ValueRange,
                "checkValidIntValue",
                RANGE_CHECK_INT,
                linker,
            )?),
        ]);
    }
    Ok(())
}

fn support_interval(builtin: Builtin, unit: bool) -> (i32, i32) {
    use abi::{Field, Unit};
    if unit {
        match builtin {
            YEAR => (Unit::Years as i32, Unit::Eras as i32),
            YEAR_MONTH => (Unit::Months as i32, Unit::Eras as i32),
            DATE | CHRONO_DATE => (Unit::Days as i32, Unit::Eras as i32),
            LocalTime => (0, Unit::HalfDays as i32),
            _ => (0, Unit::Eras as i32),
        }
    } else {
        match builtin {
            YEAR => (Field::YearOfEra as i32, Field::Era as i32),
            YEAR_MONTH => (Field::MonthOfYear as i32, Field::Era as i32),
            JAPANESE | DATE | CHRONO_DATE => (Field::DayOfWeek as i32, Field::Era as i32),
            LocalTime => (0, Field::AmPmOfDay as i32),
            _ => (0, Field::Era as i32),
        }
    }
}

pub(in crate::wasm::bytecode) fn emit<R: Read + Seek>(
    builtin: Builtin,
    method: Method,
    linker: &mut Linker<R>,
) -> Result<Body> {
    use ValType::{I32, I64};
    if builtin == STAMP && matches!(method, Method::Until) {
        return calendar::until(linker);
    }
    if method.is_abstract(builtin) {
        return Ok(Body::new([], vec![W::Unreachable, W::End]));
    }
    if matches!(builtin, CHRONO_DATE | ChronoLocalDateTime | STAMP)
        && matches!(method, Method::With(_) | Method::Plus(..))
    {
        return calendar::emit(builtin, method, linker);
    }
    let selector = method.selector();
    let mut code = Vec::new();
    if matches!(method, Method::Supported(_)) {
        code.extend([
            W::LocalGet(selector),
            W::RefIsNull,
            W::If(BlockType::Empty),
            W::I32Const(0),
            W::Return,
            W::End,
        ]);
    } else {
        if matches!(method, Method::Until) {
            code.extend([
                W::LocalGet(1),
                W::Call(from(builtin, linker)?),
                W::LocalSet(1),
            ]);
        }
        nonnull(selector, linker, &mut code);
    }
    let enum_kind = if method.unit() {
        Builtin::ChronoUnit
    } else {
        Builtin::ChronoField
    };
    let enum_type = linker.classes.load_builtin(enum_kind);
    code.extend([
        W::LocalGet(selector),
        W::RefTestNonNull(HeapType::Concrete(enum_type)),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    custom(method, selector, linker, &mut code)?;
    // Custom units and fields return Temporal. Concrete implementations
    // must enforce their covariant return type, including bridge calls.
    if matches!(method, Method::With(_) | Method::Plus(..)) {
        let class = linker.classes.load_builtin(builtin);
        linker.checked_cast(class, selector, &mut code);
    }
    code.extend([W::Return, W::End]);
    if matches!(method, Method::Supported(false)) && builtin == JAPANESE {
        for f in abi::japanese::ALIGNED {
            field(enum_type, 1, selector, &mut code);
            code.extend([
                W::I32Const(f as i32),
                W::I32Eq,
                W::If(BlockType::Empty),
                W::I32Const(0),
                W::Return,
                W::End,
            ]);
        }
    }
    if matches!(method, Method::Supported(false)) && builtin == MONTH_DAY {
        for component in [abi::Field::MonthOfYear, abi::Field::DayOfMonth] {
            field(enum_type, 1, selector, &mut code);
            code.extend([W::I32Const(component as i32), W::I32Eq]);
        }
        code.extend([W::I32Or, W::End]);
        return Ok(Body::new([], code));
    }
    if let Method::Supported(unit) = method {
        let (min, max) = support_interval(builtin, unit);
        field(enum_type, 1, selector, &mut code);
        code.extend([
            W::I32Const(min),
            W::I32Sub,
            W::I32Const(max - min),
            W::I32LeU,
            W::End,
        ]);
        return Ok(Body::new([], code));
    }
    if matches!(builtin, YEAR | YEAR_MONTH) && method.unit() {
        let (min, max) = support_interval(builtin, true);
        field(enum_type, 1, selector, &mut code);
        code.extend([
            W::I32Const(min),
            W::I32Sub,
            W::I32Const(max - min),
            W::I32GtU,
            W::If(BlockType::Empty),
            W::Call(crate::wasm::bytecode::concat::word(
                "Unsupported unit: ",
                linker,
            )),
            W::LocalGet(selector),
            W::Call(virtual_call(
                Builtin::ChronoUnit,
                "toString",
                "()Ljava/lang/String;",
                linker,
            )?),
            W::Call(linker.concatenate_strings(2)),
            W::LocalSet(selector),
        ]);
        throw_new_with_message(
            linker.exception(zoned_date_time::Class::UnsupportedField.builtin()),
            W::LocalGet(selector),
            &mut code,
        );
        code.push(W::End);
    }
    let first = if matches!(method, Method::With(_)) {
        3
    } else {
        selector + 1
    };
    let (status, message) = (first + 4, first + 5);
    code.extend([
        W::I32Const(i32::from(linker.classes.target_release())),
        W::I32Const(
            method.operation_arg()
                | match builtin {
                    MINGUO => abi::shifted::MINGUO,
                    THAI => abi::shifted::THAI,
                    HIJRAH => abi::hijrah::CALENDAR,
                    JAPANESE => abi::japanese::CALENDAR,
                    _ => 0,
                },
        ),
    ]);
    field(enum_type, 1, selector, &mut code);
    coordinates(builtin, 0, linker, &mut code);
    if matches!(method, Method::Until) {
        coordinates(builtin, 1, linker, &mut code);
    } else {
        code.push(match method {
            Method::With(_) => W::LocalGet(2),
            Method::Plus(_, _) => W::LocalGet(1),
            Method::Get(int) => W::I64Const(i64::from(int)),
            _ => W::I64Const(0),
        });
        code.push(W::I64Const(match builtin {
            YEAR => abi::YEAR_ONLY,
            YEAR_MONTH => abi::YEAR_MONTH,
            MONTH_DAY => abi::MONTH_DAY,
            _ => 0,
        }));
    }
    let chars = linker.classes.load("[C")?;
    let string = linker.runtime_string();
    code.extend([
        W::ArrayNewFixed {
            array_type_index: chars,
            array_size: 0,
        },
        W::Call(linker.import(Import::ChronoOp)),
    ]);
    code.extend((first..=message).rev().map(W::LocalSet));
    code.extend([
        W::LocalGet(status),
        W::If(BlockType::Empty),
        W::LocalGet(message),
        W::RefCastNonNull(HeapType::Concrete(chars)),
        W::StructNew(string),
        W::LocalSet(message),
    ]);
    for (error, ty) in [
        (
            abi::UNSUPPORTED,
            zoned_date_time::Class::UnsupportedField.builtin(),
        ),
        (
            crate::wasm::archive_runtime::local_date::OVERFLOW,
            Builtin::ArithmeticException,
        ),
    ] {
        code.extend([
            W::LocalGet(status),
            W::I32Const(error),
            W::I32Eq,
            W::If(BlockType::Empty),
        ]);
        throw_new_with_message(linker.exception(ty), W::LocalGet(message), &mut code);
        code.push(W::End);
    }
    if builtin == HIJRAH {
        code.extend([
            W::LocalGet(status),
            W::I32Const(crate::wasm::archive_runtime::local_date::HIJRAH_BOUNDS),
            W::I32Eq,
            W::If(BlockType::Empty),
        ]);
        throw_new_with_message(
            linker.exception(Builtin::ArrayIndexOutOfBoundsException),
            W::LocalGet(message),
            &mut code,
        );
        code.push(W::End);
    }
    throw_new_with_message(
        linker.exception(Builtin::DateTimeException),
        W::LocalGet(message),
        &mut code,
    );
    code.push(W::End);
    match method {
        Method::Range => {
            code.extend((first..first + 4).map(W::LocalGet));
            code.push(W::StructNew(linker.builtin_instance(Builtin::ValueRange)));
        }
        Method::With(_) | Method::Plus(_, _) => {
            if matches!(
                builtin,
                DATE | YEAR | YEAR_MONTH | MINGUO | THAI | JAPANESE | HIJRAH
            ) {
                field(linker.classes.load_builtin(builtin), 0, 0, &mut code);
                code.extend([W::LocalGet(first), W::I64Eq]);
                // LocalDate.with(EPOCH_DAY, ...) calls ofEpochDay even if
                // the day is unchanged. Other date fields reuse the receiver.
                if builtin == DATE && matches!(method, Method::With(_)) {
                    field(enum_type, 1, selector, &mut code);
                    code.extend([
                        W::I32Const(abi::Field::EpochDay as i32),
                        W::I32Ne,
                        W::I32And,
                    ]);
                }
                code.extend([
                    W::If(BlockType::Empty),
                    W::LocalGet(0),
                    W::Return,
                    W::End,
                ]);
            }
            local_result(builtin, method, first, linker, &mut code)?;
        }
        Method::Get(_) | Method::Until => {
            code.push(W::LocalGet(first));
            if matches!(method, Method::Get(true)) {
                code.push(W::I32WrapI64);
            }
        }
        Method::Supported(_) => unreachable!(),
    }
    code.push(W::End);
    Ok(Body::new([I64, I64, I64, I64, I32, PAYLOAD], code))
}
