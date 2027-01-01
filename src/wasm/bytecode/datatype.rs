//! XML Schema calendar and duration value types. Immutable char arrays carry
//! fields between the guest and the pure Rust lexical and arithmetic routines.
mod calendar;
mod duration;
mod emit;
use super::{
    documents::{cast, field, nonnull, throw, virtual_call},
    exceptions::{Builtin, PAYLOAD},
    link::Linker,
};
use crate::{
    java::classfile::{ABSTRACT, FINAL, MethodRef, PROTECTED, PUBLIC, STATIC},
    wasm::archive_runtime::Import,
};
use Class::*;
use anyhow::Result;
use std::io::{Read, Seek};
use wasm_encoder::{BlockType, HeapType, Instruction as W, RefType, ValType};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Class {
    Constants,
    Field,
    Factory,
    Calendar,
    Duration,
    ConfigException,
    FactoryImpl,
    CalendarImpl,
    DurationImpl,
}
impl Class {
    pub(super) const ALL: &'static [Self] = &[
        Constants,
        Field,
        Factory,
        Calendar,
        Duration,
        ConfigException,
        FactoryImpl,
        CalendarImpl,
        DurationImpl,
    ];
    pub(super) fn name(self) -> &'static str {
        match self {
            Constants => "javax/xml/datatype/DatatypeConstants",
            Field => "javax/xml/datatype/DatatypeConstants$Field",
            Factory => "javax/xml/datatype/DatatypeFactory",
            Calendar => "javax/xml/datatype/XMLGregorianCalendar",
            Duration => "javax/xml/datatype/Duration",
            ConfigException => "javax/xml/datatype/DatatypeConfigurationException",
            FactoryImpl => "com/sun/org/apache/xerces/internal/jaxp/datatype/DatatypeFactoryImpl",
            CalendarImpl => {
                "com/sun/org/apache/xerces/internal/jaxp/datatype/XMLGregorianCalendarImpl"
            }
            DurationImpl => "com/sun/org/apache/xerces/internal/jaxp/datatype/DurationImpl",
        }
    }
    pub(super) fn parent(self) -> Builtin {
        match self {
            ConfigException => Builtin::Exception,
            FactoryImpl => Builtin::Datatype(Factory),
            CalendarImpl => Builtin::Datatype(Calendar),
            DurationImpl => Builtin::Datatype(Duration),
            _ => Builtin::Object,
        }
    }
    pub(super) fn access(self) -> u16 {
        PUBLIC
            | match self {
                Constants | Field => FINAL,
                Calendar | Duration | Factory => ABSTRACT,
                _ => 0,
            }
    }
    pub(super) fn fields(self) -> &'static [ValType] {
        match self {
            Field => &[ValType::I32, PAYLOAD],
            Calendar => &[PAYLOAD; 2],
            Duration => &[PAYLOAD],
            _ => &[],
        }
    }
    pub(super) fn interfaces(self) -> &'static [Builtin] {
        match self {
            Calendar => &[Builtin::Cloneable],
            CalendarImpl | DurationImpl => &[Builtin::Serializable],
            _ => &[],
        }
    }
    pub(super) fn since(self) -> u16 {
        8
    }
}

const UNDEF: i32 = i32::MIN;
type Output = Result<(String, i32), i32>;
fn number(x: i32) -> Output {
    Ok((String::new(), x))
}
fn text(s: String) -> Output {
    Ok((s, 0))
}
fn missing() -> Output {
    Err(0)
}
const INVALID: i32 = 1;
const STATE: i32 = 2;
const UNSUPPORTED: i32 = 3;
const CAL_PARSE: i32 = 1;
const CAL_CHECK: i32 = 2;
const CAL_FORMAT: i32 = 3;
const CAL_TYPE: i32 = 4;
const CAL_VALID: i32 = 5;
const CAL_NORMAL: i32 = 6;
const CAL_COMPARE: i32 = 7;
const CAL_ADD: i32 = 8;
const CAL_HASH: i32 = 9;
const CAL_GET: i32 = 10;
const CAL_SET: i32 = 20;
const CAL_BIG: i32 = 30;
const CAL_GET_BIG: i32 = 40;
const CAL_ZONE: i32 = 47;
const DUR_FRACTION: i32 = 87;
const DUR_NORMAL: i32 = 88;
const DUR_PARSE: i32 = 50;
const DUR_MILLIS: i32 = 53;
const DUR_CHECK: i32 = 56;
const DUR_SET: i32 = 60;
const DUR_BIG: i32 = 70;
const DUR_GET: i32 = 80;
const DUR_FIELD: i32 = 90;
const DUR_ISSET: i32 = 91;
const DUR_FORMAT: i32 = 92;
const DUR_TYPE: i32 = 93;
const DUR_COMPARE: i32 = 94;
const DUR_NEG: i32 = 95;
const DUR_ADD: i32 = 96;
const DUR_SUB: i32 = 97;
const DUR_MUL: i32 = 98;
const DUR_HASH: i32 = 99;

/// Runs a value operation. A missing array denotes either an absent field
/// (zero status) or a Java exception identified by its nonzero status.
pub fn host(op: i32, a: &str, b: &str, arg: i64) -> (Option<String>, i32) {
    let result = if op < DUR_PARSE {
        calendar::apply(op, a, b, arg)
    } else {
        duration::apply(op, a, b, arg)
    };
    match result {
        Ok((s, n)) => (Some(s), n),
        Err(n) => (None, n),
    }
}

#[derive(Clone, Copy)]
pub(super) enum Method {
    Init,
    FactoryInit,
    FromGregorian,
    ToGregorian(bool),
    TimeZone,
    Elapsed(bool, u8),
    Provider(u8),
    Get(u32),
    // A factory argument maps to an XML field by its position in
    // calendar::Date or duration::Fields. Digits 0..7 select primitive
    // arguments, a..h select BigInteger/BigDecimal arguments at the
    // corresponding index. S and J select lexical and millisecond forms.
    NewCalendar(&'static str),
    NewDuration(i32, &'static str),
    Clear,
    Reset,
    Clone,
    Set(i32, bool),
    SetTime(&'static str),
    Int(i32),
    Big(i32),
    FieldValue(bool),
    Display(i32),
    CalendarText,
    Schema(i32),
    Compare(Class, i32),
    Update(i32),
    DurationOp(i32, bool),
}
impl Method {
    runtime_methods! {
        [fn] class, name, descriptor => Self;
        (Factory, "newXMLGregorianCalendar", "(Ljava/util/GregorianCalendar;)Ljavax/xml/datatype/XMLGregorianCalendar;") => Self::FromGregorian,
        (Calendar, "toGregorianCalendar", "()Ljava/util/GregorianCalendar;") => Self::ToGregorian(false),
        (Calendar, "toGregorianCalendar", "(Ljava/util/TimeZone;Ljava/util/Locale;Ljavax/xml/datatype/XMLGregorianCalendar;)Ljava/util/GregorianCalendar;") => Self::ToGregorian(true),
        (Calendar, "getTimeZone", "(I)Ljava/util/TimeZone;") => Self::TimeZone,
        (Duration, "addTo", "(Ljava/util/Calendar;)V") => Self::Elapsed(false, 0),
        (Duration, "addTo", "(Ljava/util/Date;)V") => Self::Elapsed(true, 0),
        (Duration, "getTimeInMillis", "(Ljava/util/Calendar;)J") => Self::Elapsed(false, 1),
        (Duration, "getTimeInMillis", "(Ljava/util/Date;)J") => Self::Elapsed(true, 1),
        (Duration, "normalizeWith", "(Ljava/util/Calendar;)Ljavax/xml/datatype/Duration;") => Self::Elapsed(false, 2),
        (Factory, "<init>", "()V") => Self::FactoryInit,
        (Factory, "newDefaultInstance", "()Ljavax/xml/datatype/DatatypeFactory;") => Self::Provider(0),
        (Factory, "newInstance", "()Ljavax/xml/datatype/DatatypeFactory;") => Self::Provider(1),
        (Factory, "newInstance", "(Ljava/lang/String;Ljava/lang/ClassLoader;)Ljavax/xml/datatype/DatatypeFactory;") => Self::Provider(2),
        (Factory, "newDuration", "(Ljava/lang/String;)Ljavax/xml/datatype/Duration;") => Self::NewDuration(0, "S"),
        (Factory, "newDuration", "(J)Ljavax/xml/datatype/Duration;") => Self::NewDuration(0, "J"),
        (Factory, "newDuration", "(ZLjava/math/BigInteger;Ljava/math/BigInteger;Ljava/math/BigInteger;Ljava/math/BigInteger;Ljava/math/BigInteger;Ljava/math/BigDecimal;)Ljavax/xml/datatype/Duration;") => Self::NewDuration(0, "6abcdef"),
        (Factory, "newDuration", "(ZIIIIII)Ljavax/xml/datatype/Duration;") => Self::NewDuration(0, "6012345"),
        (Factory, "newDurationDayTime", "(Ljava/lang/String;)Ljavax/xml/datatype/Duration;") => Self::NewDuration(1, "S"),
        (Factory, "newDurationDayTime", "(J)Ljavax/xml/datatype/Duration;") => Self::NewDuration(1, "J"),
        (Factory, "newDurationDayTime", "(ZLjava/math/BigInteger;Ljava/math/BigInteger;Ljava/math/BigInteger;Ljava/math/BigInteger;)Ljavax/xml/datatype/Duration;") => Self::NewDuration(1, "6cdef"),
        (Factory, "newDurationDayTime", "(ZIIII)Ljavax/xml/datatype/Duration;") => Self::NewDuration(1, "62345"),
        (Factory, "newDurationYearMonth", "(Ljava/lang/String;)Ljavax/xml/datatype/Duration;") => Self::NewDuration(2, "S"),
        (Factory, "newDurationYearMonth", "(J)Ljavax/xml/datatype/Duration;") => Self::NewDuration(2, "J"),
        (Factory, "newDurationYearMonth", "(ZLjava/math/BigInteger;Ljava/math/BigInteger;)Ljavax/xml/datatype/Duration;") => Self::NewDuration(2, "6ab"),
        (Factory, "newDurationYearMonth", "(ZII)Ljavax/xml/datatype/Duration;") => Self::NewDuration(2, "601"),
        (Factory, "newXMLGregorianCalendar", "()Ljavax/xml/datatype/XMLGregorianCalendar;") => Self::NewCalendar(""),
        (Factory, "newXMLGregorianCalendar", "(Ljava/lang/String;)Ljavax/xml/datatype/XMLGregorianCalendar;") => Self::NewCalendar("S"),
        (Factory, "newXMLGregorianCalendar", "(Ljava/math/BigInteger;IIIIILjava/math/BigDecimal;I)Ljavax/xml/datatype/XMLGregorianCalendar;") => Self::NewCalendar("a12345g7"),
        (Factory, "newXMLGregorianCalendar", "(IIIIIIII)Ljavax/xml/datatype/XMLGregorianCalendar;") => Self::NewCalendar("01234567"),
        (Factory, "newXMLGregorianCalendarDate", "(IIII)Ljavax/xml/datatype/XMLGregorianCalendar;") => Self::NewCalendar("0127"),
        (Factory, "newXMLGregorianCalendarTime", "(IIII)Ljavax/xml/datatype/XMLGregorianCalendar;") => Self::NewCalendar("3457"),
        (Factory, "newXMLGregorianCalendarTime", "(IIILjava/math/BigDecimal;I)Ljavax/xml/datatype/XMLGregorianCalendar;") => Self::NewCalendar("345g7"),
        (Factory, "newXMLGregorianCalendarTime", "(IIIII)Ljavax/xml/datatype/XMLGregorianCalendar;") => Self::NewCalendar("34567"),
        (Field, "toString", "()Ljava/lang/String;") => Self::Get(1),
        (Field, "getId", "()I") => Self::Get(0),
        (Calendar, "<init>", "()V") => Self::Init,
        (Calendar, "clear", "()V") => Self::Clear,
        (Calendar, "reset", "()V") => Self::Reset,
        (Calendar, "setYear", "(Ljava/math/BigInteger;)V") => Self::Set(0, true),
        (Calendar, "setYear", "(I)V") => Self::Set(0, false),
        (Calendar, "setMonth", "(I)V") => Self::Set(1, false),
        (Calendar, "setDay", "(I)V") => Self::Set(2, false),
        (Calendar, "setTimezone", "(I)V") => Self::Set(7, false),
        (Calendar, "setTime", "(III)V") => Self::SetTime("345"),
        (Calendar, "setHour", "(I)V") => Self::Set(3, false),
        (Calendar, "setMinute", "(I)V") => Self::Set(4, false),
        (Calendar, "setSecond", "(I)V") => Self::Set(5, false),
        (Calendar, "setMillisecond", "(I)V") => Self::Set(6, false),
        (Calendar, "setFractionalSecond", "(Ljava/math/BigDecimal;)V") => Self::Set(6, true),
        (Calendar, "setTime", "(IIILjava/math/BigDecimal;)V") => Self::SetTime("345g"),
        (Calendar, "setTime", "(IIII)V") => Self::SetTime("3456"),
        (Calendar, "getEon", "()Ljava/math/BigInteger;") => Self::Big(CAL_GET_BIG + 1),
        (Calendar, "getYear", "()I") => Self::Int(CAL_GET),
        (Calendar, "getEonAndYear", "()Ljava/math/BigInteger;") => Self::Big(CAL_GET_BIG),
        (Calendar, "getMonth", "()I") => Self::Int(CAL_GET + 1),
        (Calendar, "getDay", "()I") => Self::Int(CAL_GET + 2),
        (Calendar, "getTimezone", "()I") => Self::Int(CAL_GET + 7),
        (Calendar, "getHour", "()I") => Self::Int(CAL_GET + 3),
        (Calendar, "getMinute", "()I") => Self::Int(CAL_GET + 4),
        (Calendar, "getSecond", "()I") => Self::Int(CAL_GET + 5),
        (Calendar, "getMillisecond", "()I") => Self::Int(CAL_GET + 6),
        (Calendar, "getFractionalSecond", "()Ljava/math/BigDecimal;") => Self::Big(CAL_GET_BIG + 6),
        (Calendar, "compare", "(Ljavax/xml/datatype/XMLGregorianCalendar;)I") => Self::Compare(Calendar, 0),
        (Calendar, "normalize", "()Ljavax/xml/datatype/XMLGregorianCalendar;") => Self::Update(CAL_NORMAL),
        (Calendar, "equals", "(Ljava/lang/Object;)Z") => Self::Compare(Calendar, 1),
        (Calendar, "hashCode", "()I") => Self::Int(CAL_HASH),
        (Calendar, "toXMLFormat", "()Ljava/lang/String;") => Self::Display(CAL_FORMAT),
        (Calendar, "getXMLSchemaType", "()Ljavax/xml/namespace/QName;") => Self::Schema(CAL_TYPE),
        (Calendar, "toString", "()Ljava/lang/String;") => Self::CalendarText,
        (Calendar, "isValid", "()Z") => Self::Int(CAL_VALID),
        (Calendar, "add", "(Ljavax/xml/datatype/Duration;)V") => Self::Update(CAL_ADD),
        (Calendar, "clone", "()Ljava/lang/Object;") => Self::Clone,
        (Duration, "<init>", "()V") => Self::Init,
        (Duration, "getXMLSchemaType", "()Ljavax/xml/namespace/QName;") => Self::Schema(DUR_TYPE),
        (Duration, "getSign", "()I") => Self::Int(DUR_GET + 6),
        (Duration, "getYears", "()I") => Self::Int(DUR_GET),
        (Duration, "getMonths", "()I") => Self::Int(DUR_GET + 1),
        (Duration, "getDays", "()I") => Self::Int(DUR_GET + 2),
        (Duration, "getHours", "()I") => Self::Int(DUR_GET + 3),
        (Duration, "getMinutes", "()I") => Self::Int(DUR_GET + 4),
        (Duration, "getSeconds", "()I") => Self::Int(DUR_GET + 5),
        (Duration, "getField", "(Ljavax/xml/datatype/DatatypeConstants$Field;)Ljava/lang/Number;") => Self::FieldValue(false),
        (Duration, "isSet", "(Ljavax/xml/datatype/DatatypeConstants$Field;)Z") => Self::FieldValue(true),
        (Duration, "add", "(Ljavax/xml/datatype/Duration;)Ljavax/xml/datatype/Duration;") => Self::DurationOp(DUR_ADD, false),
        (Duration, "subtract", "(Ljavax/xml/datatype/Duration;)Ljavax/xml/datatype/Duration;") => Self::DurationOp(DUR_SUB, false),
        (Duration, "multiply", "(I)Ljavax/xml/datatype/Duration;") => Self::DurationOp(DUR_MUL, true),
        (Duration, "multiply", "(Ljava/math/BigDecimal;)Ljavax/xml/datatype/Duration;") => Self::DurationOp(DUR_MUL, false),
        (Duration, "negate", "()Ljavax/xml/datatype/Duration;") => Self::DurationOp(DUR_NEG, false),
        (Duration, "compare", "(Ljavax/xml/datatype/Duration;)I") => Self::Compare(Duration, 0),
        (Duration, "isLongerThan", "(Ljavax/xml/datatype/Duration;)Z") => Self::Compare(Duration, 3),
        (Duration, "isShorterThan", "(Ljavax/xml/datatype/Duration;)Z") => Self::Compare(Duration, 2),
        (Duration, "equals", "(Ljava/lang/Object;)Z") => Self::Compare(Duration, 1),
        (Duration, "hashCode", "()I") => Self::Int(DUR_HASH),
        (Duration, "toString", "()Ljava/lang/String;") => Self::Display(DUR_FORMAT),
    }
    pub(super) fn find(class: Class, name: &str, descriptor: &str) -> Option<Self> {
        Self::operation(class, name, descriptor)
    }
    pub(super) fn signatures(class: Class) -> impl Iterator<Item = (&'static str, &'static str)> {
        Self::operation_signatures(class)
    }
    pub(super) fn since(self) -> u16 {
        if matches!(self, Self::Provider(0)) {
            9
        } else {
            8
        }
    }
    pub(super) fn access(self) -> u16 {
        match self {
            Self::Provider(_) => PUBLIC | STATIC,
            Self::FactoryInit => PROTECTED,
            _ => PUBLIC,
        }
    }
}
