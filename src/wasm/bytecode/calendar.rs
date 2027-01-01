//! Java object layouts and calls into the native calendar state.

mod builder;
mod names;
mod protected;
pub(super) use protected::PROTECTED_FIELDS;
mod zoned;

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, HeapType, Instruction as W, RefType, ValType};

use crate::{
    java::classfile::{ABSTRACT, BRIDGE, FINAL, PROTECTED, PUBLIC, STATIC, SYNTHETIC},
    wasm::archive_runtime::{Import, calendar as abi},
};

use super::{
    Body,
    concat::word,
    documents::{cast, field, nonnull, throw, virtual_call, virtual_call_from},
    exceptions::{self, Builtin, PAYLOAD},
    instant::static_call,
    legacy_time_zone,
    link::Linker,
};

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum Class {
    Calendar,
    Gregorian,
    Builder,
    Buddhist,
    Japanese,
}

impl Class {
    pub const ALL: [Self; 5] = [Self::Calendar, Self::Gregorian, Self::Builder, Self::Buddhist, Self::Japanese];

    pub fn name(self) -> &'static str {
        match self {
            Self::Calendar => "java/util/Calendar",
            Self::Gregorian => "java/util/GregorianCalendar",
            Self::Builder => "java/util/Calendar$Builder",
            Self::Buddhist => "sun/util/BuddhistCalendar",
            Self::Japanese => "java/util/JapaneseImperialCalendar",
        }
    }

    pub fn parent(self) -> Builtin {
        match self {
            Self::Calendar | Self::Builder => Builtin::Object,
            Self::Buddhist => Self::Gregorian.builtin(),
            Self::Gregorian | Self::Japanese => Self::Calendar.builtin(),
        }
    }

    pub fn access(self) -> u16 {
        match self {
            Self::Calendar => PUBLIC | ABSTRACT,
            Self::Gregorian | Self::Builder | Self::Buddhist => PUBLIC,
            Self::Japanese => FINAL,
        }
    }

    pub fn fields(self) -> &'static [ValType] {
        match self {
            Self::Calendar => &[
                ValType::Ref(RefType::EXTERNREF), PAYLOAD,
                PAYLOAD, PAYLOAD, ValType::I64, ValType::I32, ValType::I32, ValType::I32,
            ],
            Self::Gregorian | Self::Buddhist | Self::Japanese => &[],
            Self::Builder => &[ValType::Ref(RefType::EXTERNREF), PAYLOAD, PAYLOAD],
        }
    }

    fn builtin(self) -> Builtin {
        Builtin::Calendar(self)
    }
}

pub(super) const STATE: u32 = 0;
const ZONE: u32 = 1;
const STRUCT: HeapType = HeapType::Abstract {
    shared: false,
    ty: wasm_encoder::AbstractHeapType::Struct,
};

#[derive(Clone, Copy)]
pub(super) enum Method {
    Builder(builder::Action),
    Types,
    Locales,
    Factory(bool),
    ZoneFactory(bool),
    Init(bool, u32),
    ZoneInit(bool),
    Abstract,
    Compute(i32),
    Complete,
    InternalGet,
    Display(bool),
    FieldGet(i32),
    FieldSet,
    FieldClear,
    SetDate(u32),
    IntGetter(i32),
    IntSetter(i32),
    Clear,
    Time,
    SetTime,
    GetZone,
    SetZone,
    ToInstant,
    FromZoned,
    ToZoned,
    Date(i32),
    SetDateObject(i32),
    Kind,
    Description,
    Clone,
    Leap,
    Add,
    Roll(bool),
    WeekSupported(bool),
    WeekUnsupported,
    SetWeekDate,
    Equals,
    Hash,
    Before,
    After,
    Compare(bool),
}

impl Method {
    const CALENDAR: &[(&str, &str, Self)] = &[
        ("complete", "()V", Self::Complete),
        ("internalGet", "(I)I", Self::InternalGet),
        ("computeFields", "()V", Self::Compute(abi::COMPUTE_FIELDS)),
        ("computeTime", "()V", Self::Compute(abi::COMPUTE_TIME)),
        ("getAvailableCalendarTypes", "()Ljava/util/Set;", Self::Types),
        ("getAvailableLocales", "()[Ljava/util/Locale;", Self::Locales),
        ("<init>", "()V", Self::Init(false, 0)),
        ("<init>", "(Ljava/util/TimeZone;Ljava/util/Locale;)V", Self::ZoneInit(true)),
        (
            "getInstance",
            "()Ljava/util/Calendar;",
            Self::Factory(false),
        ),
        (
            "getInstance",
            "(Ljava/util/Locale;)Ljava/util/Calendar;",
            Self::Factory(true),
        ),
        (
            "getInstance",
            "(Ljava/util/TimeZone;)Ljava/util/Calendar;",
            Self::ZoneFactory(false),
        ),
        (
            "getInstance",
            "(Ljava/util/TimeZone;Ljava/util/Locale;)Ljava/util/Calendar;",
            Self::ZoneFactory(true),
        ),
        ("getDisplayName", "(IILjava/util/Locale;)Ljava/lang/String;", Self::Display(false)),
        ("getDisplayNames", "(IILjava/util/Locale;)Ljava/util/Map;", Self::Display(true)),
        ("toString", "()Ljava/lang/String;", Self::Description),
        ("get", "(I)I", Self::FieldGet(abi::FIELD)),
        ("isSet", "(I)Z", Self::FieldGet(abi::IS_SET)),
        ("set", "(II)V", Self::FieldSet),
        ("set", "(III)V", Self::SetDate(3)),
        ("set", "(IIIII)V", Self::SetDate(5)),
        ("set", "(IIIIII)V", Self::SetDate(6)),
        ("clear", "()V", Self::Clear),
        ("clear", "(I)V", Self::FieldClear),
        ("getTimeInMillis", "()J", Self::Time),
        ("setTimeInMillis", "(J)V", Self::SetTime),
        ("getTimeZone", "()Ljava/util/TimeZone;", Self::GetZone),
        ("setTimeZone", "(Ljava/util/TimeZone;)V", Self::SetZone),
        ("toInstant", "()Ljava/time/Instant;", Self::ToInstant),
        ("getTime", "()Ljava/util/Date;", Self::Date(abi::TIME)),
        (
            "setTime",
            "(Ljava/util/Date;)V",
            Self::SetDateObject(abi::SET_TIME),
        ),
        ("isLenient", "()Z", Self::IntGetter(abi::LENIENT)),
        ("setLenient", "(Z)V", Self::IntSetter(abi::SET_LENIENT)),
        ("getFirstDayOfWeek", "()I", Self::IntGetter(abi::FIRST_DAY)),
        (
            "setFirstDayOfWeek",
            "(I)V",
            Self::IntSetter(abi::SET_FIRST_DAY),
        ),
        (
            "getMinimalDaysInFirstWeek",
            "()I",
            Self::IntGetter(abi::MIN_DAYS),
        ),
        (
            "setMinimalDaysInFirstWeek",
            "(I)V",
            Self::IntSetter(abi::SET_MIN_DAYS),
        ),
        ("getCalendarType", "()Ljava/lang/String;", Self::Kind),
        ("clone", "()Ljava/lang/Object;", Self::Clone),
        ("equals", "(Ljava/lang/Object;)Z", Self::Equals),
        ("hashCode", "()I", Self::Hash),
        ("before", "(Ljava/lang/Object;)Z", Self::Before),
        ("after", "(Ljava/lang/Object;)Z", Self::After),
        ("compareTo", "(Ljava/util/Calendar;)I", Self::Compare(false)),
        ("compareTo", "(Ljava/lang/Object;)I", Self::Compare(true)),
        ("add", "(II)V", Self::Abstract),
        ("roll", "(IZ)V", Self::Abstract),
        ("roll", "(II)V", Self::Roll(false)),
        ("getMinimum", "(I)I", Self::Abstract),
        ("getMaximum", "(I)I", Self::Abstract),
        ("getGreatestMinimum", "(I)I", Self::Abstract),
        ("getLeastMaximum", "(I)I", Self::Abstract),
        (
            "getActualMinimum",
            "(I)I",
            Self::FieldGet(abi::ACTUAL_MINIMUM),
        ),
        (
            "getActualMaximum",
            "(I)I",
            Self::FieldGet(abi::ACTUAL_MAXIMUM),
        ),
        ("isWeekDateSupported", "()Z", Self::WeekSupported(false)),
        ("getWeekYear", "()I", Self::WeekUnsupported),
        ("getWeeksInWeekYear", "()I", Self::WeekUnsupported),
        ("setWeekDate", "(III)V", Self::WeekUnsupported),
    ];

    const GREGORIAN: &[(&str, &str, Self)] = &[
        ("computeFields", "()V", Self::Compute(abi::COMPUTE_FIELDS)),
        ("computeTime", "()V", Self::Compute(abi::COMPUTE_TIME)),
        ("clone", "()Ljava/lang/Object;", Self::Clone),
        ("getTimeZone", "()Ljava/util/TimeZone;", Self::GetZone),
        ("setTimeZone", "(Ljava/util/TimeZone;)V", Self::SetZone),
        ("from", "(Ljava/time/ZonedDateTime;)Ljava/util/GregorianCalendar;", Self::FromZoned),
        ("toZonedDateTime", "()Ljava/time/ZonedDateTime;", Self::ToZoned),
        ("<init>", "()V", Self::Init(false, 0)),
        ("<init>", "(Ljava/util/Locale;)V", Self::Init(true, 0)),
        ("<init>", "(Ljava/util/TimeZone;)V", Self::ZoneInit(false)),
        (
            "<init>",
            "(Ljava/util/TimeZone;Ljava/util/Locale;)V",
            Self::ZoneInit(true),
        ),
        ("<init>", "(III)V", Self::Init(false, 3)),
        ("<init>", "(IIIII)V", Self::Init(false, 5)),
        ("<init>", "(IIIIII)V", Self::Init(false, 6)),
        (
            "getGregorianChange",
            "()Ljava/util/Date;",
            Self::Date(abi::CUTOVER),
        ),
        (
            "setGregorianChange",
            "(Ljava/util/Date;)V",
            Self::SetDateObject(abi::SET_CUTOVER),
        ),
        ("isLeapYear", "(I)Z", Self::Leap),
        ("equals", "(Ljava/lang/Object;)Z", Self::Equals),
        ("hashCode", "()I", Self::Hash),
        ("add", "(II)V", Self::Add),
        ("roll", "(IZ)V", Self::Roll(true)),
        ("roll", "(II)V", Self::Roll(false)),
        ("getMinimum", "(I)I", Self::FieldGet(abi::MINIMUM)),
        ("getMaximum", "(I)I", Self::FieldGet(abi::MAXIMUM)),
        (
            "getGreatestMinimum",
            "(I)I",
            Self::FieldGet(abi::GREATEST_MINIMUM),
        ),
        (
            "getLeastMaximum",
            "(I)I",
            Self::FieldGet(abi::LEAST_MAXIMUM),
        ),
        (
            "getActualMinimum",
            "(I)I",
            Self::FieldGet(abi::ACTUAL_MINIMUM),
        ),
        (
            "getActualMaximum",
            "(I)I",
            Self::FieldGet(abi::ACTUAL_MAXIMUM),
        ),
        ("getCalendarType", "()Ljava/lang/String;", Self::Kind),
        ("isWeekDateSupported", "()Z", Self::WeekSupported(true)),
        ("getWeekYear", "()I", Self::IntGetter(abi::WEEK_YEAR)),
        (
            "getWeeksInWeekYear",
            "()I",
            Self::IntGetter(abi::WEEKS_IN_YEAR),
        ),
        ("setWeekDate", "(III)V", Self::SetWeekDate),
    ];

    fn declarations(class: Class) -> &'static [(&'static str, &'static str, Self)] {
        match class {
            Class::Calendar => Self::CALENDAR,
            Class::Gregorian => Self::GREGORIAN,
            Class::Builder => builder::METHODS,
            Class::Buddhist => &[("getCalendarType", "()Ljava/lang/String;", Self::Kind)],
            Class::Japanese => &[
                ("getCalendarType", "()Ljava/lang/String;", Self::Kind),
                ("add", "(II)V", Self::Add),
                ("roll", "(IZ)V", Self::Roll(true)),
                ("roll", "(II)V", Self::Roll(false)),
                ("getMinimum", "(I)I", Self::FieldGet(abi::MINIMUM)),
                ("getMaximum", "(I)I", Self::FieldGet(abi::MAXIMUM)),
                ("getGreatestMinimum", "(I)I", Self::FieldGet(abi::GREATEST_MINIMUM)),
                ("getLeastMaximum", "(I)I", Self::FieldGet(abi::LEAST_MAXIMUM)),
            ],
        }
    }

    pub fn find(class: Class, name: &str, descriptor: &str) -> Option<Self> {
        Self::declarations(class)
            .iter()
            .find_map(|&(n, d, op)| ((n, d) == (name, descriptor)).then_some(op))
    }

    pub fn signatures(class: Class) -> impl Iterator<Item = (&'static str, &'static str)> {
        Self::declarations(class)
            .iter()
            .map(|&(name, descriptor, _)| (name, descriptor))
    }

    pub fn access(self, class: Class) -> u16 {
        match self {
            Self::Locales => PUBLIC | STATIC | crate::java::classfile::SYNCHRONIZED,
            Self::Types | Self::Factory(_) | Self::ZoneFactory(_) | Self::FromZoned => PUBLIC | STATIC,
            Self::Init(..) | Self::ZoneInit(_) if class == Class::Calendar => PROTECTED,
            Self::Builder(builder::Action::Fields) => PUBLIC | crate::java::classfile::VARARGS,
            Self::Abstract => PUBLIC | ABSTRACT,
            Self::InternalGet => PROTECTED | FINAL,
            Self::Compute(_) if class == Class::Calendar => PROTECTED | ABSTRACT,
            Self::Compute(_) | Self::Complete => PROTECTED,
            Self::Compare(true) => PUBLIC | BRIDGE | SYNTHETIC,
            Self::SetDate(_)
            | Self::Clear
            | Self::FieldClear
            | Self::FieldGet(abi::IS_SET)
            | Self::Date(abi::TIME)
            | Self::SetDateObject(abi::SET_TIME)
            | Self::ToInstant
            | Self::WeekSupported(true) => PUBLIC | FINAL,
            _ => PUBLIC,
        }
    }

    pub fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        let mut locals = Vec::new();
        match self {
            Self::Display(map) => locals = names::emit(class, map, linker, &mut code)?,
            Self::Types => builder::available_types(class, linker, &mut code)?,
            Self::Locales => code.push(W::Call(static_call(
                class,
                Builtin::Text(super::text::Class::DateFormat),
                "getAvailableLocales",
                "()[Ljava/util/Locale;",
                linker,
            )?)),
            Self::Builder(action) => locals = action.emit(class, linker, &mut code)?,
            Self::Factory(locale) | Self::ZoneFactory(locale) => {
                let explicit = matches!(self, Self::ZoneFactory(_));
                let zone = u32::from(locale) + u32::from(explicit);
                locals.push(PAYLOAD);
                select_zone(class, explicit.then_some(0), zone, false, linker, &mut code)?;
                let state = zone + 1;
                locals.push(ValType::Ref(RefType::EXTERNREF));
                initialize_as(
                    locale.then_some(u32::from(explicit)),
                    zone,
                    abi::FACTORY,
                    linker,
                    &mut code,
                )?;
                // Keep the Java subtype and the native year numbering in sync.
                code.extend([
                    W::LocalTee(state),
                    W::RefAsNonNull,
                    W::I32Const(abi::KIND),
                    W::I32Const(0),
                    W::I64Const(0),
                    W::Call(linker.import(Import::CalendarOp)),
                    W::Drop,
                    W::I32WrapI64,
                    W::LocalSet(state + 1),
                ]);
                locals.push(ValType::I32);
                for (kind, target) in [
                    (abi::builder::BUDDHIST, Class::Buddhist),
                    (abi::builder::JAPANESE, Class::Japanese),
                ] {
                    code.extend([
                        W::LocalGet(state + 1),
                        W::I32Const(kind),
                        W::I32Eq,
                        W::If(BlockType::Empty),
                        W::LocalGet(state),
                        W::LocalGet(zone),
                    ]);
                    protected::new_instance(linker.builtin_instance(target.builtin()), &mut code);
                    code.extend([W::Return, W::End]);
                }
                code.extend([W::LocalGet(state), W::LocalGet(zone)]);
                protected::new_instance(linker.builtin_instance(Class::Gregorian.builtin()), &mut code);
            }
            Self::Init(locale, _) | Self::ZoneInit(locale) => {
                let count = if let Self::Init(_, count) = self {
                    count
                } else {
                    0
                };
                let explicit = matches!(self, Self::ZoneInit(_));
                let zone = 1 + count + u32::from(locale) + u32::from(explicit);
                locals.push(PAYLOAD);
                select_zone(class, explicit.then_some(1), zone, true, linker, &mut code)?;
                code.extend([W::LocalGet(0), cast(class)]);
                let empty =
                    count != 0 || linker.classes.builtin(class) == Some(Class::Calendar.builtin());
                initialize(
                    locale.then_some(1 + u32::from(explicit)),
                    zone,
                    empty,
                    linker,
                    &mut code,
                )?;
                code.push(W::StructSet {
                    struct_type_index: class,
                    field_index: STATE,
                });
                store_zone(class, 0, zone, &mut code);
                protected::initialize(class, 0, linker, &mut code)?;
                if count != 0 {
                    constructor_date(class, count, linker, &mut code)?;
                }
            }
            Self::Abstract => code.push(W::Unreachable),
            Self::Compute(op) => {
                if op == abi::COMPUTE_TIME {
                    code.extend([W::LocalGet(0), cast(class)]);
                    field(class, abi::TIME_SET, 0, &mut code);
                }
                operation(class, op, W::I32Const(0), &[W::I64Const(0)], linker, &mut code);
                code.push(W::Drop);
                if op == abi::COMPUTE_TIME {
                    // Only updateTime() marks the instant as valid.
                    code.push(W::StructSet { struct_type_index: class, field_index: abi::TIME_SET });
                }
            }
            Self::Complete => protected::complete(class, linker, &mut code)?,
            Self::InternalGet => protected::internal_get(class, linker, &mut code)?,
            Self::FieldGet(abi::FIELD) => {
                field(class, ZONE, 0, &mut code);
                code.extend([W::RefIsNull, W::If(BlockType::Empty)]);
                zone_null(linker, &mut code);
                code.push(W::End);
                let complete = virtual_call_from(class, Class::Calendar.builtin(), "complete", "()V", linker)?;
                code.extend([W::LocalGet(0), W::Call(complete)]);
                protected::internal_get(class, linker, &mut code)?;
            }
            Self::FieldGet(op @ (abi::ACTUAL_MINIMUM | abi::ACTUAL_MAXIMUM)) => {
                locals.push(ValType::I32);
                call(
                    class,
                    op,
                    W::LocalGet(1),
                    &[W::I64Const(0)],
                    linker,
                    &mut code,
                );
                code.extend([
                    W::LocalTee(2),
                    W::If(BlockType::Empty),
                    W::LocalGet(2),
                    W::I32Const(abi::INVALID_FIELD),
                    W::I32Eq,
                    W::If(BlockType::Empty),
                ]);
                throw(Builtin::ArrayIndexOutOfBoundsException, linker, &mut code);
                code.push(W::End);
                throw(Builtin::IllegalArgumentException, linker, &mut code);
                code.extend([W::End, W::I32WrapI64]);
            }
            Self::GetZone => field(class, ZONE, 0, &mut code),
            Self::SetZone => {
                store_zone(class, 0, 1, &mut code);
                code.extend([
                    W::LocalGet(1),
                    W::RefIsNull,
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                ]);
                field(class, STATE, 0, &mut code);
                code.push(W::RefAsNonNull);
                zone_handle(1, linker, &mut code)?;
                code.extend([W::Call(linker.import(Import::CalendarSetZone)), W::End]);
                protected::set_flag(class, abi::FIELDS_SET, false, &mut code);
                protected::set_flag(class, abi::ALL_FIELDS, false, &mut code);
            }
            Self::ToInstant => {
                let get =
                    virtual_call(Class::Calendar.builtin(), "getTimeInMillis", "()J", linker)?;
                let convert = static_call(
                    class,
                    Builtin::Instant,
                    "ofEpochMilli",
                    "(J)Ljava/time/Instant;",
                    linker,
                )?;
                code.extend([W::LocalGet(0), W::Call(get), W::Call(convert)]);
            }
            Self::FromZoned => locals.extend(zoned::from(linker, &mut code)?),
            Self::ToZoned => zoned::to(class, linker, &mut code)?,
            Self::FieldGet(op) => {
                operation(
                    class,
                    op,
                    W::LocalGet(1),
                    &[W::I64Const(0)],
                    linker,
                    &mut code,
                );
                code.push(W::I32WrapI64);
            }
            Self::FieldSet | Self::Add | Self::FieldClear => {
                let (op, value) = match self {
                    Self::Add => (abi::ADD, vec![W::LocalGet(2), W::I64ExtendI32S]),
                    Self::FieldSet => (abi::SET_FIELD, vec![W::LocalGet(2), W::I64ExtendI32S]),
                    _ => (abi::CLEAR_FIELD, vec![W::I64Const(0)]),
                };
                operation(class, op, W::LocalGet(1), &value, linker, &mut code);
                code.push(W::Drop);
            }
            Self::Roll(direction) => {
                let mut amount = vec![W::LocalGet(2), W::I64ExtendI32S];
                if direction {
                    amount.extend([W::I64Const(2), W::I64Mul, W::I64Const(1), W::I64Sub]);
                }
                operation(class, abi::ROLL, W::LocalGet(1), &amount, linker, &mut code);
                code.push(W::Drop);
            }
            Self::SetDate(count) => date_fields(count, linker, &mut code)?,
            Self::IntGetter(op) | Self::Date(op) => {
                if matches!(self, Self::Date(abi::TIME)) {
                    let get =
                        virtual_call(Class::Calendar.builtin(), "getTimeInMillis", "()J", linker)?;
                    code.extend([W::LocalGet(0), W::Call(get)]);
                } else {
                    operation(
                        class,
                        op,
                        W::I32Const(0),
                        &[W::I64Const(0)],
                        linker,
                        &mut code,
                    );
                }
                if matches!(self, Self::Date(_)) {
                    code.extend([
                        crate::wasm::bytecode::date::EMPTY_PENDING,
                        W::StructNew(linker.builtin_instance(Builtin::Date)),
                    ]);
                } else {
                    code.push(W::I32WrapI64);
                }
            }
            Self::IntSetter(op) => {
                operation(
                    class,
                    op,
                    W::I32Const(0),
                    &[W::LocalGet(1), W::I64ExtendI32S],
                    linker,
                    &mut code,
                );
                code.push(W::Drop);
            }
            Self::Time => protected::time(class, linker, &mut code)?,
            Self::Clear | Self::SetTime => {
                if matches!(self, Self::SetTime) {
                    field(class, abi::FIELDS, 0, &mut code);
                    code.extend([W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty),
                        W::LocalGet(0), cast(class), W::LocalGet(1),
                        W::StructSet { struct_type_index: class, field_index: abi::MILLIS }]);
                    protected::set_flag(class, abi::TIME_SET, true, &mut code);
                    protected::set_flag(class, abi::FIELDS_SET, false, &mut code);
                    protected::set_flag(class, abi::ALL_FIELDS, false, &mut code);
                    let compute = virtual_call_from(class, Class::Calendar.builtin(), "computeFields", "()V", linker)?;
                    code.extend([W::LocalGet(0), W::Call(compute)]);
                    protected::set_flag(class, abi::FIELDS_SET, true, &mut code);
                    protected::set_flag(class, abi::ALL_FIELDS, true, &mut code);
                    code.extend([W::Return, W::End]);
                }
                let (op, value) = match self {
                    Self::Clear => (abi::CLEAR, W::I64Const(0)),
                    _ => (abi::SET_TIME, W::LocalGet(1)),
                };
                operation(class, op, W::I32Const(0), &[value], linker, &mut code);
                code.push(W::Drop);
            }
            Self::SetDateObject(op) => {
                nonnull(1, linker, &mut code);
                let get = virtual_call(Builtin::Date, "getTime", "()J", linker)?;
                let millis = [W::LocalGet(1), W::Call(get)];
                if op == abi::SET_TIME {
                    let set =
                        virtual_call(Class::Calendar.builtin(), "setTimeInMillis", "(J)V", linker)?;
                    code.push(W::LocalGet(0));
                    code.extend(millis);
                    code.push(W::Call(set));
                } else {
                    operation(class, op, W::I32Const(0), &millis, linker, &mut code);
                    code.push(W::Drop);
                }
            }
            Self::Description => {
                let chars = linker.classes.load("[C")?;
                let string = linker.runtime_string();
                protected::sync(class, 0, true, linker, &mut code);
                field(class, STATE, 0, &mut code);
                code.extend([
                    W::RefAsNonNull,
                    W::LocalGet(0),
                    W::Call(virtual_call(Builtin::Object, "getClass", "()Ljava/lang/Class;", linker)?),
                    W::Call(virtual_call(Builtin::Class, "getName", "()Ljava/lang/String;", linker)?),
                ]);
                code.extend(super::standard::backing(string, chars));
                field(class, ZONE, 0, &mut code);
                code.push(W::Call(static_call(class, Builtin::String, "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", linker)?));
                code.extend(super::standard::backing(string, chars));
                code.extend([W::Call(linker.import(Import::CalendarText)), W::StructNew(string)]);
            }
            Self::Kind => {
                if let Some(Builtin::Calendar(kind)) = linker.classes.builtin(class)
                    && kind != Class::Calendar
                {
                    let name = match kind {
                        Class::Buddhist => "buddhist",
                        Class::Japanese => "japanese",
                        _ => "gregory",
                    };
                    code.push(W::Call(word(name, linker)));
                } else {
                    let get_class =
                        virtual_call(Builtin::Object, "getClass", "()Ljava/lang/Class;", linker)?;
                    let name =
                        virtual_call(Builtin::Class, "getName", "()Ljava/lang/String;", linker)?;
                    code.extend([W::LocalGet(0), W::Call(get_class), W::Call(name)]);
                }
            }
            Self::Clone => {
                let calendar = ValType::Ref(RefType {
                    nullable: true,
                    heap_type: HeapType::Concrete(class),
                });
                locals.extend([calendar, PAYLOAD]);
                code.extend([
                    W::LocalGet(0),
                    W::Call(linker.object_clone()),
                    W::RefCastNonNull(HeapType::Concrete(class)),
                    W::LocalTee(1),
                ]);
                field(class, ZONE, 0, &mut code);
                code.extend([
                    W::LocalTee(2),
                    W::RefIsNull,
                    W::If(BlockType::Result(ValType::Ref(RefType::EXTERNREF))),
                ]);
                field(class, STATE, 0, &mut code);
                code.extend([
                    W::RefAsNonNull,
                    W::Call(linker.import(Import::CalendarCopy)),
                    W::Else,
                    W::LocalGet(2),
                    W::Call(virtual_call(
                        legacy_time_zone::Class::Zone.builtin(),
                        "clone",
                        "()Ljava/lang/Object;",
                        linker,
                    )?),
                    W::LocalSet(2),
                ]);
                field(class, STATE, 0, &mut code);
                code.push(W::RefAsNonNull);
                zone_handle(2, linker, &mut code)?;
                code.extend([
                    W::Call(linker.import(Import::CalendarCopyZone)),
                    W::End,
                    W::StructSet {
                        struct_type_index: class,
                        field_index: STATE,
                    },
                ]);
                store_zone(class, 1, 2, &mut code);
                protected::clone_arrays(class, linker, &mut code)?;
                code.push(W::LocalGet(1));
            }
            Self::Equals | Self::Before | Self::After | Self::Compare(_) => {
                self.comparison(class, linker, &mut code)?;
            }
            Self::Hash => {
                let gregorian = linker.classes.builtin(class) == Some(Class::Gregorian.builtin());
                operation(
                    class,
                    abi::HASH,
                    W::I32Const(i32::from(gregorian)),
                    &[W::I64Const(0)],
                    linker,
                    &mut code,
                );
                code.push(W::I32WrapI64);
            }
            Self::Leap => {
                operation(
                    class,
                    abi::LEAP,
                    W::I32Const(0),
                    &[W::LocalGet(1), W::I64ExtendI32S],
                    linker,
                    &mut code,
                );
                code.push(W::I32WrapI64);
            }
            Self::WeekSupported(value) => code.push(W::I32Const(i32::from(value))),
            Self::WeekUnsupported => {
                throw(Builtin::UnsupportedOperationException, linker, &mut code)
            }
            Self::SetWeekDate => {
                let packed = [
                    W::LocalGet(3),
                    W::I64ExtendI32S,
                    W::I64Const(32),
                    W::I64Shl,
                    W::LocalGet(2),
                    W::I64ExtendI32U,
                    W::I64Or,
                ];
                operation(
                    class,
                    abi::SET_WEEK_DATE,
                    W::LocalGet(1),
                    &packed,
                    linker,
                    &mut code,
                );
                code.push(W::Drop);
            }
        }
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
    fn comparison<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<()> {
        let calendar = linker.classes.load_builtin(Class::Calendar.builtin());
        if matches!(self, Self::Equals | Self::Before | Self::After) {
            let target = if matches!(self, Self::Equals) {
                class
            } else {
                calendar
            };
            code.extend([
                W::LocalGet(1),
                W::RefTestNonNull(HeapType::Concrete(target)),
                W::I32Eqz,
                W::If(BlockType::Empty),
                W::I32Const(0),
                W::Return,
                W::End,
            ]);
        }
        if matches!(self, Self::Before | Self::After | Self::Compare(true)) {
            if matches!(self, Self::Compare(true)) {
                code.push(W::LocalGet(1));
                linker.checked_cast(calendar, 1, code);
                code.push(W::Drop);
            }
            let compare = virtual_call(
                Class::Calendar.builtin(),
                "compareTo",
                "(Ljava/util/Calendar;)I",
                linker,
            )?;
            code.extend([W::LocalGet(0), W::LocalGet(1), W::Call(compare)]);
            if matches!(self, Self::Before | Self::After) {
                code.extend([
                    W::I32Const(0),
                    if matches!(self, Self::Before) {
                        W::I32LtS
                    } else {
                        W::I32GtS
                    },
                ]);
            }
        } else {
            nonnull(1, linker, code);
            let op = if matches!(self, Self::Equals) {
                code.extend([
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::RefEq,
                    W::If(BlockType::Empty),
                    W::I32Const(1),
                    W::Return,
                    W::End,
                ]);
                if class == calendar {
                    abi::EQUAL_CALENDAR
                } else {
                    abi::EQUAL_GREGORIAN
                }
            } else {
                abi::COMPARE_TIME
            };
            field(class, STATE, 0, code);
            code.push(W::RefAsNonNull);
            field(calendar, STATE, 1, code);
            code.extend([
                W::RefAsNonNull,
                W::I32Const(op),
                W::Call(linker.import(Import::CalendarCompare)),
                W::If(BlockType::Empty),
            ]);
            throw(Builtin::IllegalArgumentException, linker, code);
            code.push(W::End);
        }
        Ok(())
    }
}

fn initialize<R: Read + Seek>(
    locale: Option<u32>,
    zone: u32,
    empty: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let kind = if empty {
        abi::EMPTY_GREGORIAN
    } else {
        abi::GREGORIAN
    };
    initialize_as(locale, zone, kind, linker, code)
}

fn initialize_as<R: Read + Seek>(
    locale: Option<u32>,
    zone: u32,
    kind: i32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    if let Some(locale) = locale {
        nonnull(locale, linker, code);
        code.extend([W::LocalGet(locale), W::RefCastNonNull(STRUCT)]);
    } else {
        code.push(W::RefNull(STRUCT));
    }
    zone_handle(zone, linker, code)?;
    code.extend([
        W::I32Const(i32::from(linker.classes.target_release())),
        W::I32Const(kind),
    ]);
    if kind == abi::EMPTY_GREGORIAN {
        code.push(W::I64Const(0));
    } else {
        code.extend([W::I32Const(0), W::Call(linker.import(Import::SystemTime))]);
    }
    code.push(W::Call(linker.import(Import::CalendarNewZone)));
    Ok(())
}

// A Java TimeZone subclass need not have native rules. Keep the Java
// object for Calendar callbacks and give the native state its raw offset.
fn zone_handle<R: Read + Seek>(
    zone: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let raw = virtual_call(legacy_time_zone::Class::Zone.builtin(), "getRawOffset", "()I", linker)?;
    legacy_time_zone::state(zone, linker, code);
    code.extend([
        W::RefIsNull,
        W::If(BlockType::Result(ValType::Ref(RefType::EXTERNREF))),
        W::I32Const(0),
        W::ArrayNewDefault(linker.classes.load("[C")?),
        W::LocalGet(zone),
        W::Call(raw),
        W::Call(linker.import(Import::SimpleZoneNew)),
        W::Else,
    ]);
    legacy_time_zone::state(zone, linker, code);
    code.extend([W::End, W::RefAsNonNull]);
    Ok(())
}

fn select_zone<R: Read + Seek>(
    caller: u32,
    explicit: Option<u32>,
    zone: u32,
    constructor: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    if let Some(local) = explicit {
        if constructor {
            code.extend([W::LocalGet(local), W::RefIsNull, W::If(BlockType::Empty)]);
            zone_null(linker, code);
            code.push(W::End);
        } else {
            nonnull(local, linker, code);
        }
        code.push(W::LocalGet(local));
    } else {
        code.push(W::Call(legacy_time_zone::default_zone(caller, linker)?));
    }
    code.push(W::LocalSet(zone));
    Ok(())
}

fn zone_null<R: Read + Seek>(linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    let release = linker.classes.target_release();
    if release >= 17 {
        let parameter = if release == 17 { "<local4>" } else { "tz" };
        let detail = word(
            &format!(
                "Cannot invoke \"java.util.TimeZone.getOffset(long)\" because \"{parameter}\" is null"
            ),
            linker,
        );
        exceptions::throw_new_with_message(
            linker.exception(Builtin::NullPointerException),
            W::Call(detail),
            code,
        );
    } else {
        throw(Builtin::NullPointerException, linker, code);
    }
}

fn store_zone(class: u32, target: u32, from: u32, code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalGet(target),
        cast(class),
        W::LocalGet(from),
        W::StructSet {
            struct_type_index: class,
            field_index: ZONE,
        },
    ]);
}

fn date_fields<R: Read + Seek>(
    count: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let set = virtual_call(Class::Calendar.builtin(), "set", "(II)V", linker)?;
    for (field, local) in [1, 2, 5, 11, 12, 13].into_iter().zip(1..=count) {
        code.extend([
            W::LocalGet(0),
            W::I32Const(field),
            W::LocalGet(local),
            W::Call(set),
        ]);
    }
    Ok(())
}

fn constructor_date<R: Read + Seek>(
    class: u32,
    count: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    date_fields(3, linker, code)?;
    let hour = if count >= 5 {
        W::LocalGet(4)
    } else {
        W::I32Const(0)
    };
    operation(
        class,
        abi::INIT_HOUR,
        W::I32Const(0),
        &[hour.clone(), W::I64ExtendI32S],
        linker,
        code,
    );
    code.push(W::Drop);
    let set = virtual_call(Class::Calendar.builtin(), "set", "(II)V", linker)?;
    let minute = if count >= 5 {
        W::LocalGet(5)
    } else {
        W::I32Const(0)
    };
    let second = if count == 6 {
        W::LocalGet(6)
    } else {
        W::I32Const(0)
    };
    for (field, value) in [(11, hour), (12, minute), (13, second)] {
        code.extend([W::LocalGet(0), W::I32Const(field), value, W::Call(set)]);
    }
    Ok(())
}

fn operation<R: Read + Seek>(
    class: u32,
    op: i32,
    index: W<'static>,
    value: &[W<'static>],
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    call(class, op, index, value, linker, code);
    code.push(W::If(BlockType::Empty));
    let error = match op {
        abi::SET_FIELD | abi::CLEAR_FIELD | abi::IS_SET | abi::RAW_FIELD | abi::MINIMUM..=abi::LEAST_MAXIMUM => {
            Builtin::ArrayIndexOutOfBoundsException
        }
        _ => Builtin::IllegalArgumentException,
    };
    throw(error, linker, code);
    code.push(W::End);
}

fn call<R: Read + Seek>(
    class: u32,
    op: i32,
    index: W<'static>,
    value: &[W<'static>],
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    protected::sync(class, 0, true, linker, code);
    field(class, STATE, 0, code);
    code.extend([W::RefAsNonNull, W::I32Const(op), index]);
    code.extend_from_slice(value);
    code.push(W::Call(linker.import(Import::CalendarOp)));
    protected::sync(class, 0, false, linker, code);
}
