//! ISO field singletons. Query the guest accessor before doing calendar
//! arithmetic so partial dates and custom temporal classes can participate.
use super::week_field::{chrono_field, chrono_unit};
use super::*;
use crate::wasm::{
    archive_runtime::{Import, chrono::week},
    bytecode::{
        boxing::Primitive,
        collections, exceptions,
        instant::static_call,
        language, local_date,
        zoned_date_time::{self, Class as Zoned},
    },
};
use Builtin::IsoField;
use W::*;
use wasm_encoder::BlockType;
mod resolve;

pub(in crate::wasm::bytecode) const CONSTANTS: &[&str] = &[
    "DAY_OF_QUARTER",
    "QUARTER_OF_YEAR",
    "WEEK_OF_WEEK_BASED_YEAR",
    "WEEK_BASED_YEAR",
];
pub(in crate::wasm::bytecode) const MEMBERS: &[&str] = &[
    super::week_unit::CONSTANTS[0],
    super::week_unit::CONSTANTS[1],
    CONSTANTS[0],
    CONSTANTS[1],
    CONSTANTS[2],
    CONSTANTS[3],
];
pub(in crate::wasm::bytecode) const FIELDS: &[ValType] = &[PAYLOAD; 4];
const LABEL: u32 = 2;
const LIMITS: u32 = 3;
const BASE: u32 = 4;
const LIMIT: u32 = 5;
const RESOLVE: &str = "(Ljava/util/Map;Ljava/time/temporal/TemporalAccessor;Ljava/time/format/ResolverStyle;)Ljava/time/temporal/TemporalAccessor;";
const SUPPORT: &str = "(Ljava/time/temporal/TemporalAccessor;)Z";
const REFINE: &str = "(Ljava/time/temporal/TemporalAccessor;)Ljava/time/temporal/ValueRange;";
const EMPTY: BlockType = BlockType::Empty;
use crate::wasm::bytecode::Code;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Day,
    Quarter,
    Week,
    Year,
}
use Kind::*;
const KINDS: [Kind; 4] = [Day, Quarter, Week, Year];
const LABELS: [&str; 4] = [
    "DayOfQuarter",
    "QuarterOfYear",
    "WeekOfWeekBasedYear",
    "WeekBasedYear",
];

pub(in crate::wasm::bytecode) fn constant<R: Read + Seek>(
    class: u32,
    ordinal: usize,
    l: &mut Linker<R>,
    c: &mut Code,
) {
    let kind = KINDS[ordinal];
    word(CONSTANTS[ordinal], l, c);
    c.push(I32Const(ordinal as i32));
    word(LABELS[ordinal], l, c);
    let limits = match kind {
        Day => [1, 1, 90, 92],
        Quarter => [1, 1, 4, 4],
        Week => week::Field::WeekBased.range(),
        Year => week::Field::WeekBasedYear.range(),
    };
    c.extend(limits.map(I64Const));
    c.push(StructNew(l.builtin_instance(Builtin::ValueRange)));
    match kind {
        Day => chrono_unit(Unit::Days, l, c),
        Quarter => super::week_unit::unit(true, l, c),
        Week => chrono_unit(Unit::Weeks, l, c),
        Year => super::week_unit::unit(false, l, c),
    }
    match kind {
        Day => super::week_unit::unit(true, l, c),
        Quarter => chrono_unit(Unit::Years, l, c),
        Week => super::week_unit::unit(false, l, c),
        Year => chrono_unit(Unit::Forever, l, c),
    }
    c.push(StructNew(class));
}
#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Values,
    ValueOf,
    Text(bool),
    Base(bool),
    Flag(bool),
    Range(bool),
    Supported,
    Get,
    Adjust,
    Resolve,
}
impl Method {
    runtime_methods! {
        [pub(in crate::wasm::bytecode) fn] class, name, descriptor => Self;
        (IsoField,"values","()[Ljava/time/temporal/IsoFields$Field;") => Self::Values,
        (IsoField,"valueOf","(Ljava/lang/String;)Ljava/time/temporal/IsoFields$Field;") => Self::ValueOf,
        (IsoField,"toString","()Ljava/lang/String;") => Self::Text(false),
        (IsoField,"getDisplayName","(Ljava/util/Locale;)Ljava/lang/String;") => Self::Text(true),
        (IsoField,"getBaseUnit" | "getRangeUnit","()Ljava/time/temporal/TemporalUnit;") => Self::Base(name=="getBaseUnit"),
        (IsoField,"isDateBased" | "isTimeBased","()Z") => Self::Flag(name=="isDateBased"),
        (IsoField,"range",RANGE) => Self::Range(false),
        (IsoField,"isSupportedBy","(Ljava/time/temporal/TemporalAccessor;)Z") => Self::Supported,
        (IsoField,"getFrom",GET_FROM) => Self::Get,
        (IsoField,"rangeRefinedBy","(Ljava/time/temporal/TemporalAccessor;)Ljava/time/temporal/ValueRange;") => Self::Range(true),
        (IsoField,"adjustInto",ADJUST_INTO) => Self::Adjust,
        (IsoField,"resolve",RESOLVE) => Self::Resolve,
    }
    pub fn signatures(class: Class) -> impl Iterator<Item = (&'static str, &'static str)> {
        Self::operation_signatures(class)
    }

    pub fn access(self) -> u16 {
        PUBLIC
            | if matches!(self, Self::Values | Self::ValueOf) {
                STATIC
            } else {
                0
            }
    }
    pub fn emit<R: Read + Seek>(
        self,
        class: u32,
        l: &mut Linker<R>,
        mut code: Code,
    ) -> Result<Body> {
        let c = &mut code;
        let mut locals = vec![];
        match self {
            Self::Values => enums::values(IsoField, l, c)?,
            Self::ValueOf => enums::value_of(IsoField, l, c),
            Self::Text(display) => {
                if display {
                    zoned_date_time::require_nonnull(1, "locale", l, c);
                    when(Week, class, c);
                    super::display_name(None, l, c)?;
                    c.extend([Return, End]);
                }
                field(class, LABEL, 0, c);
            }
            Self::Base(base) => field(class, if base { BASE } else { LIMIT }, 0, c),
            Self::Flag(date) => c.push(I32Const(i32::from(date))),
            Self::Range(false) => field(class, LIMITS, 0, c),
            Self::Supported => {
                nonnull(1, l, c);
                for kind in KINDS {
                    when(kind, class, c);
                    let fields: &[_] = match kind {
                        Day => &[Field::DayOfYear, Field::MonthOfYear, Field::Year],
                        Quarter => &[Field::MonthOfYear],
                        _ => &[Field::EpochDay],
                    };
                    for &f in fields {
                        c.push(LocalGet(1));
                        chrono_field(f, l, c);
                        c.extend([
                            Call(virtual_call(ACCESSOR, "isSupported", FIELD_ARG, l)?),
                            I32Eqz,
                            If(EMPTY),
                            I32Const(0),
                            Return,
                            End,
                        ]);
                    }
                    is_iso(class, 1, l, c)?;
                    c.extend([Return, End]);
                }
                c.push(Unreachable);
            }
            Self::Get | Self::Range(true) | Self::Adjust => {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    Call(virtual_call(FIELD, "isSupportedBy", SUPPORT, l)?),
                    I32Eqz,
                    If(EMPTY),
                ]);
                word("Unsupported field: ", l, c);
                field(class, LABEL, 0, c);
                c.extend([Call(l.concatenate_strings(2)), LocalSet(1)]);
                exceptions::throw_new_with_message(
                    l.exception(Zoned::UnsupportedField.builtin()),
                    LocalGet(1),
                    c,
                );
                c.push(End);
                if matches!(self, Self::Adjust) {
                    field(class, LIMITS, 0, c);
                    c.extend([
                        LocalGet(2),
                        LocalGet(0),
                        Call(virtual_call(
                            Builtin::ValueRange,
                            "checkValidValue",
                            RANGE_CHECK,
                            l,
                        )?),
                        Drop,
                    ]);
                }
                for kind in KINDS {
                    when(kind, class, c);
                    match self {
                        Self::Range(_) => refined(kind, class, l, c)?,
                        Self::Adjust => adjust(kind, l, c)?,
                        _ => value(kind, class, l, c)?,
                    }
                    c.extend([Return, End]);
                }
                c.push(Unreachable);
            }
            Self::Resolve => locals = resolve::emit(class, l, c)?,
        }
        c.push(End);
        Ok(Body::new(locals, code))
    }
}

fn when(class_kind: Kind, class: u32, c: &mut Code) {
    field(class, 1, 0, c);
    c.extend([I32Const(class_kind as i32), I32Eq, If(EMPTY)]);
}

pub(super) fn is_iso<R: Read + Seek>(
    class: u32,
    receiver: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let cal = Zoned::Chronology.builtin();
    c.extend([
        LocalGet(receiver),
        Call(static_call(
            class,
            cal,
            "from",
            "(Ljava/time/temporal/TemporalAccessor;)Ljava/time/chrono/Chronology;",
            l,
        )?),
    ]);
    if l.classes.target_release() >= 21 {
        c.push(Call(virtual_call(cal, "isIsoBased", "()Z", l)?));
    } else {
        zoned_date_time::iso(l, c);
        c.push(RefEq);
    }
    Ok(())
}

fn read<R: Read + Seek>(f: Field, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    c.push(LocalGet(1));
    chrono_field(f, l, c);
    c.push(Call(virtual_call(ACCESSOR, "getLong", GET_LONG, l)?));
    Ok(())
}

fn week_op<R: Read + Seek>(kind: Kind, op: i32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let f = if kind == Week {
        week::Field::WeekBased
    } else {
        week::Field::WeekBasedYear
    };
    c.extend([I32Const(op), I32Const(f as i32)]);
    read(Field::EpochDay, l, c)?;
    c.extend([
        I32Const(1),
        I32Const(4),
        if op == week::MOVE_TO_YEAR {
            LocalGet(2)
        } else {
            I64Const(0)
        },
        Call(l.import(Import::WeekFieldOp)),
    ]);
    if op != week::LIMITS {
        c.push(Drop);
    }
    Ok(())
}

fn leap<R: Read + Seek>(class: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    read(Field::Year, l, c)?;
    c.push(Call(static_call(
        class,
        local_date::Class::Year.builtin(),
        "isLeap",
        "(J)Z",
        l,
    )?));
    Ok(())
}

fn value<R: Read + Seek>(kind: Kind, class: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    match kind {
        Quarter => {
            read(Field::MonthOfYear, l, c)?;
            c.extend([I64Const(2), I64Add, I64Const(3), I64DivS]);
        }
        Day => {
            read(Field::DayOfYear, l, c)?;
            // Subtract days preceding this quarter. March and later
            // quarters include the leap day in that prefix.
            for (month, base) in [(3, 0), (6, 90), (9, 181), (12, 273)] {
                read(Field::MonthOfYear, l, c)?;
                c.extend([
                    I64Const(month),
                    I64LeS,
                    If(BlockType::Result(ValType::I64)),
                    I64Const(base),
                ]);
                if base > 0 {
                    leap(class, l, c)?;
                    c.extend([I64ExtendI32U, I64Add]);
                }
                c.push(Else);
            }
            c.extend([Unreachable, End, End, End, End, I64Sub]);
        }
        Week | Year => week_op(kind, week::VALUE, l, c)?,
    }
    Ok(())
}

fn refined<R: Read + Seek>(kind: Kind, class: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    match kind {
        Day => {
            c.push(I64Const(1));
            read(Field::MonthOfYear, l, c)?;
            c.extend([
                I64Const(3),
                I64LeS,
                If(BlockType::Result(ValType::I64)),
                I64Const(90),
            ]);
            leap(class, l, c)?;
            c.extend([I64ExtendI32U, I64Add, Else, I64Const(91), I64Const(92)]);
            read(Field::MonthOfYear, l, c)?;
            c.extend([I64Const(6), I64LeS, Select, End]);
        }
        Week => week_op(kind, week::LIMITS, l, c)?,
        Year if l.classes.target_release() >= 21 => {
            // A week-based year uses ISO numbering, but the receiver's
            // chronology can have a narrower range of representable years.
            let chronology = Zoned::Chronology.builtin();
            c.extend([
                LocalGet(1),
                Call(static_call(
                    class,
                    chronology,
                    "from",
                    "(Ljava/time/temporal/TemporalAccessor;)Ljava/time/chrono/Chronology;",
                    l,
                )?),
            ]);
            chrono_field(Field::Year, l, c);
            c.extend([
                Call(virtual_call(
                    chronology,
                    "range",
                    "(Ljava/time/temporal/ChronoField;)Ljava/time/temporal/ValueRange;",
                    l,
                )?),
                LocalSet(1),
            ]);
            let [min, _, _, max] = week::Field::WeekBasedYear.range();
            for (name, bound, compare) in [
                ("getMinimum", min, I64GtS),
                ("getMaximum", max, I64LtS),
            ] {
                let get = virtual_call(Builtin::ValueRange, name, "()J", l)?;
                c.extend([
                    LocalGet(1), Call(get), I64Const(bound),
                    LocalGet(1), Call(get), I64Const(bound), compare, Select,
                ]);
            }
        }
        _ => {
            field(class, LIMITS, 0, c);
            return Ok(());
        }
    }
    c.push(Call(static_call(
        class,
        Builtin::ValueRange,
        "of",
        "(JJ)Ljava/time/temporal/ValueRange;",
        l,
    )?));
    Ok(())
}

fn adjust<R: Read + Seek>(kind: Kind, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    c.push(LocalGet(1));
    if kind == Year {
        chrono_field(Field::EpochDay, l, c);
        week_op(kind, week::MOVE_TO_YEAR, l, c)?;
    } else {
        if kind != Week {
            let f = if kind == Day {
                Field::DayOfYear
            } else {
                Field::MonthOfYear
            };
            chrono_field(f, l, c);
            read(f, l, c)?;
        }
        c.extend([
            LocalGet(2),
            LocalGet(0),
            LocalGet(1),
            Call(virtual_call(FIELD, "getFrom", GET_FROM, l)?),
            I64Sub,
        ]);
        if kind == Week {
            chrono_unit(Unit::Weeks, l, c);
            c.push(Call(virtual_call(TEMPORAL, "plus", PLUS, l)?));
            return Ok(());
        }
        if kind == Quarter {
            c.extend([I64Const(3), I64Mul]);
        }
        c.push(I64Add);
    }
    c.push(Call(virtual_call(TEMPORAL, "with", WITH, l)?));
    Ok(())
}
