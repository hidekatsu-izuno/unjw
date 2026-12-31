//! WasmGC values for zoned date-times, their zones, and standard formatters.

mod adjust;
mod arithmetic;
pub(super) use arithmetic::{validate_chronology, validate_local_adjustment};
mod builder;
mod decimal;
pub(super) mod chronology;
pub(super) use chronology::from_temporal as chrono_from;
mod clock;
pub(super) mod custom;
mod fields;
mod formatters;
mod adapters;
pub(super) use formatters::{message_temporal, preset};
mod offset_factory;
mod offset_values;
pub(super) mod ordering;
mod parsed;
pub(super) use parsed::{
    CALENDAR as PARSED_CALENDAR, PROVIDER_DATE, chrono_local_query, default_query, instant_from,
};
pub(super) mod resolve_date;
mod rules;
pub(in crate::wasm::bytecode) use rules::supplied::materialize;
mod provider;
mod short_ids;
mod transitions;
mod transition_rule;

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, HeapType, Instruction as W, ValType};

use crate::{
    java::classfile::{ABSTRACT, BRIDGE, FINAL, INTERFACE, PUBLIC, STATIC, SYNTHETIC},
    wasm::archive_runtime::{Import, zoned_date_time as abi},
};

use super::{
    Body,
    arrays::ARRAY_HEAP,
    concat,
    documents::{cast, field, virtual_call},
    exceptions::{self, Builtin, PAYLOAD, TAG},
    instant,
    link::{Linker, NULL_REF},
    local_date, local_date_time, local_time, temporal,
};

pub(super) const TIME_DEFINITIONS: &[&str] = &["UTC", "WALL", "STANDARD"];
const SECONDS: u32 = 0;
const NANOS: u32 = 1;
const OFFSET: u32 = 2;
const ZONE: u32 = 3;
// OffsetDateTime keeps the LocalDateTime passed to its factory in this slot.
const OFFSET_LOCAL: u32 = 3;
const ID: u32 = 0;
const TOTAL_SECONDS: u32 = 0;
const STYLE: u32 = 0;
const GET_ID: &str = "()Ljava/lang/String;";
const GET_OFFSET: &str = "()Ljava/time/ZoneOffset;";
const GET_ZONE: &str = "()Ljava/time/ZoneId;";
const GET_RULES: &str = "()Ljava/time/zone/ZoneRules;";
const TO_INSTANT: &str = "()Ljava/time/Instant;";
const ZONED: &str = "()Ljava/time/ZonedDateTime;";
const AT_INSTANT: &str = "(Ljava/time/Instant;Ljava/time/ZoneId;)Ljava/time/ZonedDateTime;";
const TO_EPOCH: &str = "()J";
const FORMAT: &str = "(Ljava/time/temporal/TemporalAccessor;)Ljava/lang/String;";
const ZONED_FORMAT: &str = "(Ljava/time/format/DateTimeFormatter;)Ljava/lang/String;";
const CHRONO_COMPARE: &str = "(Ljava/time/chrono/ChronoZonedDateTime;)Z";

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum Class {
    Zoned,
    OffsetDateTime,
    OffsetTime,
    Chrono,
    ChronoImpl,
    PeriodImpl,
    ZoneId,
    ZoneRegion,
    ZoneOffset,
    ZoneRules,
    ZoneRulesProvider,
    ZoneOffsetTransition,
    TransitionRule,
    TimeDefinition,
    Clock,
    SystemClock,
    FixedClock,
    OffsetClock,
    TickClock,
    InstantSource,
    SystemInstantSource,
    SourceClock,
    Chronology,
    AbstractChronology,
    IsoChronology,
    TextStyle,
    FormatStyle,
    DecimalStyle,
    SignStyle,
    ResolverStyle,
    Formatter,
    FormatterBuilder,
    FormatAdapter,
    Parsed,
    Queries,
    QueryValue,
    DateOrder,
    StampOrder,
    OffsetOrder,
    ChronoOrder,
    RulesError,
    UnsupportedField,
}

impl Class {
    pub const ALL: [Self; 42] = [
        Self::Zoned,
        Self::OffsetDateTime,
        Self::OffsetTime,
        Self::Chrono,
        Self::ChronoImpl,
        Self::PeriodImpl,
        Self::ZoneId,
        Self::ZoneRegion,
        Self::ZoneOffset,
        Self::ZoneRules,
        Self::ZoneRulesProvider,
        Self::ZoneOffsetTransition,
        Self::TransitionRule,
        Self::TimeDefinition,
        Self::Clock,
        Self::SystemClock,
        Self::FixedClock,
        Self::OffsetClock,
        Self::TickClock,
        Self::InstantSource,
        Self::SystemInstantSource,
        Self::SourceClock,
        Self::Chronology,
        Self::AbstractChronology,
        Self::IsoChronology,
        Self::TextStyle,
        Self::FormatStyle,
        Self::DecimalStyle,
        Self::SignStyle,
        Self::ResolverStyle,
        Self::Formatter,
        Self::FormatterBuilder,
        Self::FormatAdapter,
        Self::Parsed,
        Self::Queries,
        Self::QueryValue,
        Self::DateOrder,
        Self::StampOrder,
        Self::OffsetOrder,
        Self::ChronoOrder,
        Self::RulesError,
        Self::UnsupportedField,
    ];

    pub const fn builtin(self) -> Builtin {
        Builtin::ZonedDateTime(self)
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Zoned => "java/time/ZonedDateTime",
            Self::OffsetDateTime => "java/time/OffsetDateTime",
            Self::OffsetTime => "java/time/OffsetTime",
            Self::Chrono => "java/time/chrono/ChronoZonedDateTime",
            Self::PeriodImpl => "java/time/chrono/ChronoPeriodImpl",
            Self::ChronoImpl => "java/time/chrono/ChronoZonedDateTimeImpl",
            Self::ZoneId => "java/time/ZoneId",
            Self::ZoneRegion => "java/time/ZoneRegion",
            Self::ZoneOffset => "java/time/ZoneOffset",
            Self::ZoneRules => "java/time/zone/ZoneRules",
            Self::ZoneRulesProvider => "java/time/zone/ZoneRulesProvider",
            Self::TransitionRule => "java/time/zone/ZoneOffsetTransitionRule",
            Self::TimeDefinition => "java/time/zone/ZoneOffsetTransitionRule$TimeDefinition",
            Self::ZoneOffsetTransition => "java/time/zone/ZoneOffsetTransition",
            Self::Clock => "java/time/Clock",
            Self::SystemClock => "java/time/Clock$SystemClock",
            Self::FixedClock => "java/time/Clock$FixedClock",
            Self::OffsetClock => "java/time/Clock$OffsetClock",
            Self::TickClock => "java/time/Clock$TickClock",
            Self::InstantSource => "java/time/InstantSource",
            Self::SystemInstantSource => "java/time/Clock$SystemInstantSource",
            Self::SourceClock => "java/time/Clock$SourceClock",
            Self::Chronology => "java/time/chrono/Chronology",
            Self::AbstractChronology => "java/time/chrono/AbstractChronology",
            Self::IsoChronology => "java/time/chrono/IsoChronology",
            Self::TextStyle => "java/time/format/TextStyle",
            Self::FormatStyle => "java/time/format/FormatStyle",
            Self::DecimalStyle => "java/time/format/DecimalStyle",
            Self::SignStyle => "java/time/format/SignStyle",
            Self::ResolverStyle => "java/time/format/ResolverStyle",
            Self::Formatter => "java/time/format/DateTimeFormatter",
            Self::FormatAdapter => "unjw/internal/TemporalFormat",
            Self::FormatterBuilder => "java/time/format/DateTimeFormatterBuilder",
            Self::Parsed => "java/time/format/Parsed",
            Self::Queries => "java/time/temporal/TemporalQueries",
            Self::DateOrder => "java/time/chrono/ChronoLocalDate$TimeLineOrder",
            Self::StampOrder => "java/time/chrono/ChronoLocalDateTime$TimeLineOrder",
            Self::OffsetOrder => "java/time/OffsetDateTime$TimeLineOrder",
            Self::ChronoOrder => "java/time/chrono/ChronoZonedDateTime$TimeLineOrder",
            Self::QueryValue => "unjw/internal/TemporalQuery",
            Self::RulesError => "java/time/zone/ZoneRulesException",
            Self::UnsupportedField => "java/time/temporal/UnsupportedTemporalTypeException",
        }
    }

    pub fn parent(self) -> Builtin {
        match self {
            Self::TextStyle | Self::FormatStyle | Self::SignStyle | Self::ResolverStyle | Self::TimeDefinition => Builtin::Enum,
            Self::FormatAdapter => Builtin::Text(super::text::Class::Format),
            Self::IsoChronology => Self::AbstractChronology.builtin(),
            Self::ZoneRegion | Self::ZoneOffset => Self::ZoneId.builtin(),
            Self::SystemClock
            | Self::FixedClock
            | Self::OffsetClock
            | Self::TickClock
            | Self::SourceClock => Self::Clock.builtin(),
            Self::RulesError | Self::UnsupportedField => Builtin::DateTimeException,
            _ => Builtin::Object,
        }
    }

    pub fn access(self) -> u16 {
        match self {
            Self::Chrono | Self::Chronology | Self::InstantSource => PUBLIC | ABSTRACT | INTERFACE,
            Self::TextStyle | Self::FormatStyle | Self::SignStyle | Self::ResolverStyle | Self::TimeDefinition => {
                PUBLIC | FINAL | crate::java::classfile::ENUM
            }
            Self::ZoneId | Self::AbstractChronology | Self::Clock | Self::ZoneRulesProvider => PUBLIC | ABSTRACT,
            Self::ZoneRegion
            | Self::SystemClock
            | Self::FixedClock
            | Self::OffsetClock
            | Self::TickClock
            | Self::SystemInstantSource
            | Self::SourceClock
            | Self::Parsed
            | Self::DateOrder
            | Self::StampOrder
            | Self::OffsetOrder
            | Self::PeriodImpl
            | Self::ChronoImpl
            | Self::ChronoOrder
            | Self::QueryValue => FINAL,
            Self::RulesError | Self::UnsupportedField => PUBLIC,
            _ => PUBLIC | FINAL,
        }
    }

    pub fn since(self) -> u16 {
        match self {
            Self::InstantSource | Self::SystemInstantSource | Self::SourceClock => 17,
            _ => 8,
        }
    }

    pub fn fields(self) -> &'static [ValType] {
        match self {
            Self::ChronoImpl => &[PAYLOAD; 3],
            Self::PeriodImpl => &[ValType::I32, ValType::I32, ValType::I32, PAYLOAD],
            Self::Zoned | Self::OffsetDateTime => &[ValType::I64, ValType::I32, PAYLOAD, PAYLOAD],
            Self::OffsetTime => &[PAYLOAD, PAYLOAD],
            Self::ZoneRegion => &[PAYLOAD, PAYLOAD],
            Self::ZoneRules => &[PAYLOAD; 5],
            Self::ZoneOffsetTransition => transitions::FIELDS,
            Self::TransitionRule => transition_rule::FIELDS,
            Self::ZoneOffset => &[ValType::I32],
            Self::SystemClock => &[PAYLOAD],
            Self::TickClock => &[ValType::I64, PAYLOAD],
            Self::FixedClock | Self::OffsetClock | Self::SourceClock => &[PAYLOAD; 2],
            Self::DecimalStyle => &[ValType::I32; 4],
            Self::FormatAdapter => &[PAYLOAD;2],
            Self::Formatter => formatters::FIELDS,
            Self::FormatterBuilder => builder::FIELDS,
            Self::Parsed => parsed::FIELDS,
            Self::QueryValue => &[ValType::I32],
            _ => &[],
        }
    }

    pub fn interfaces(self, release: u16) -> Vec<Builtin> {
        use temporal::Class::{Accessor, Adjuster, Temporal};
        match self {
            Self::Chronology => vec![Builtin::Sam(super::sam::COMPARABLE)],
            Self::AbstractChronology => vec![Self::Chronology.builtin()],
            Self::IsoChronology => vec![Builtin::Serializable],
            Self::Parsed => vec![Builtin::Temporal(Accessor)],
            Self::DateOrder | Self::StampOrder | Self::OffsetOrder | Self::ChronoOrder => {
                vec![Builtin::Sam(super::sam::COMPARATOR), Builtin::Serializable]
            }
            Self::QueryValue => vec![Builtin::Temporal(temporal::Class::Query)],
            Self::Zoned => vec![
                Builtin::Temporal(Temporal),
                Self::Chrono.builtin(),
                Builtin::Serializable,
            ],
            Self::PeriodImpl => vec![
                Builtin::Temporal(temporal::Class::ChronoPeriod),
                Builtin::Serializable,
            ],
            Self::ChronoImpl => vec![Self::Chrono.builtin(), Builtin::Serializable],
            Self::Chrono => vec![
                Builtin::Temporal(Temporal),
                Builtin::Sam(super::sam::COMPARABLE),
            ],
            Self::ZoneId => vec![Builtin::Serializable],
            Self::Clock if release >= 17 => vec![Self::InstantSource.builtin()],
            Self::SystemClock
            | Self::FixedClock
            | Self::OffsetClock
            | Self::TickClock
            | Self::SourceClock => {
                vec![Builtin::Serializable]
            }
            Self::SystemInstantSource => vec![Self::InstantSource.builtin(), Builtin::Serializable],
            Self::ZoneRules | Self::TransitionRule => vec![Builtin::Serializable],
            Self::ZoneOffsetTransition => {
                vec![Builtin::Sam(super::sam::COMPARABLE), Builtin::Serializable]
            }
            Self::ZoneOffset => vec![
                Builtin::Temporal(Accessor),
                Builtin::Temporal(Adjuster),
                Builtin::Sam(super::sam::COMPARABLE),
                Builtin::Serializable,
            ],
            Self::OffsetDateTime | Self::OffsetTime => vec![
                Builtin::Temporal(Temporal),
                Builtin::Temporal(Adjuster),
                Builtin::Sam(super::sam::COMPARABLE),
                Builtin::Serializable,
            ],
            _ => Vec::new(),
        }
    }

    pub fn constants(self) -> Option<&'static [&'static str]> {
        match self {
            Self::TextStyle => Some(abi::TEXT_STYLES),
            Self::FormatStyle => Some(abi::FORMAT_STYLES),
            Self::DecimalStyle => Some(&["STANDARD"]),
            Self::SignStyle => Some(abi::SIGN_STYLES),
            Self::ResolverStyle => Some(abi::RESOLVERS),
            Self::TimeDefinition => Some(TIME_DEFINITIONS),
            Self::IsoChronology => Some(&["INSTANCE"]),
            Self::Formatter => Some(&[
                "RFC_1123_DATE_TIME",
                "ISO_ZONED_DATE_TIME",
                "ISO_OFFSET_DATE_TIME",
                "ISO_DATE",
                "ISO_TIME",
                "ISO_DATE_TIME",
                "ISO_OFFSET_DATE",
                "ISO_OFFSET_TIME",
                "ISO_LOCAL_DATE_TIME",
                "ISO_LOCAL_DATE",
                "ISO_LOCAL_TIME",
                "BASIC_ISO_DATE",
                "ISO_ORDINAL_DATE",
                "ISO_WEEK_DATE",
                "ISO_INSTANT",
            ]),
            Self::ZoneOffset => Some(&["UTC", "MIN", "MAX"]),
            Self::OffsetTime | Self::OffsetDateTime => Some(&["MIN", "MAX"]),
            Self::ZoneId => Some(&["SHORT_IDS"]),
            _ => None,
        }
    }
}

// Both chrono date-time interfaces delegate their default method to the date.
pub(super) fn date_chronology<R: Read + Seek>(
    owner: Builtin,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.extend([
        W::LocalGet(0),
        W::Call(virtual_call(
            owner,
            "toLocalDate",
            "()Ljava/time/chrono/ChronoLocalDate;",
            linker,
        )?),
        W::Call(virtual_call(
            local_date::Class::Chrono.builtin(),
            "getChronology",
            "()Ljava/time/chrono/Chronology;",
            linker,
        )?),
    ]);
    Ok(())
}

pub(super) fn iso<R: Read + Seek>(linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    let iso = linker.object_constant(IsoChronology.builtin(), "INSTANCE");
    code.extend([
        W::Call(linker.initialize(iso.owner)),
        W::GlobalGet(iso.index),
    ]);
}

pub(super) fn emit_constant<R: Read + Seek>(
    kind: Class,
    class: u32,
    name: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    if kind == Class::DecimalStyle {
        code.extend([48, 43, 45, 46].map(W::I32Const));
        code.push(W::StructNew(class));
        return Ok(());
    }
    if kind == Class::IsoChronology {
        code.push(W::StructNewDefault(class));
        return Ok(());
    }
    if kind == Class::ZoneId {
        return short_ids::constant(class, linker, code);
    }
    if matches!(kind, Class::OffsetTime | Class::OffsetDateTime) {
        let (local, factory) = if kind == Class::OffsetTime {
            (Builtin::LocalTime, offset_values::TIME_FACTORY)
        } else {
            (Builtin::LocalDateTime, offset_values::DATE_FACTORY)
        };
        // The largest positive offset gives the earliest instant.
        let offset = if name == "MIN" { "MAX" } else { "MIN" };
        for (owner, key) in [(local, name), (Class::ZoneOffset.builtin(), offset)] {
            let value = linker.object_constant(owner, key);
            code.extend([
                W::Call(linker.initialize(value.owner)),
                W::GlobalGet(value.index),
            ]);
        }
        code.push(W::Call(instant::static_call(
            class,
            kind.builtin(),
            "of",
            factory,
            linker,
        )?));
        return Ok(());
    }
    let value = match kind {
        Class::Formatter => match name {
            "RFC_1123_DATE_TIME" => abi::RFC_1123,
            "ISO_ZONED_DATE_TIME" => abi::ISO_ZONED,
            "ISO_DATE" => abi::ISO_OPTIONAL_DATE,
            "ISO_TIME" => abi::ISO_OPTIONAL_TIME,
            "ISO_DATE_TIME" => abi::ISO_OPTIONAL_DATE_TIME,
            "ISO_OFFSET_DATE" => abi::ISO_OFFSET_DATE,
            "ISO_OFFSET_TIME" => abi::ISO_OFFSET_TIME,
            "ISO_OFFSET_DATE_TIME" => abi::ISO_OFFSET,
            "ISO_LOCAL_DATE_TIME" => abi::ISO_LOCAL,
            "ISO_LOCAL_DATE" => abi::ISO_DATE,
            "ISO_LOCAL_TIME" => abi::ISO_TIME,
            "BASIC_ISO_DATE" => abi::BASIC_ISO_DATE,
            "ISO_ORDINAL_DATE" => abi::ISO_ORDINAL_DATE,
            "ISO_WEEK_DATE" => abi::ISO_WEEK_DATE,
            "ISO_INSTANT" => abi::ISO_INSTANT,
            _ => unreachable!("unknown date-time formatter constant"),
        },
        Class::ZoneOffset => match name {
            "UTC" => 0,
            "MIN" => -abi::MAX_OFFSET,
            "MAX" => abi::MAX_OFFSET,
            _ => unreachable!("unknown zone offset constant"),
        },
        _ => unreachable!("date-time class without constants"),
    };
    if kind == Class::Formatter {
        formatters::constant(value, class, linker, code);
    } else {
        code.extend([W::I32Const(value), W::StructNew(class)]);
    }
    Ok(())
}

#[derive(Clone, Copy)]
pub(super) enum Method {
    Abstract,
    Parse(bool),
    Now(bool),
    NowClock,
    AtInstant(bool),
    Format,
    FormatTo,
    Pattern(bool),
    FormatZone(bool),
    Localized(formatters::Localized),
    Resolver(bool),
    Standalone,
    TextVariant(bool),
    Display,
    EnumValues,
    EnumValueOf,
    FormatChronology(bool),
    DateChronology,
    IsoName(&'static str),
    IsoLeap,
    WithLocale,
    FormatLocale,
    Ordering(ordering::Method),
    Calendar(chronology::Method),
    Adjust(adjust::Method),
    Arithmetic(arithmetic::Method),
    Parsed(parsed::Method),
    Decimal(decimal::Method),
    Builder(builder::Method),
    Adapter(adapters::Method),
    FormatWith,
    Text,
    ZoneOf(bool),
    ZoneOfChecked,
    ZoneReplace,
    ZoneOfAlias,
    AvailableZones,
    OffsetOfSeconds,
    OffsetOfParts(u32),
    Id(Class),
    ZoneText,
    OffsetSeconds,
    ZoneHash(bool),
    ZoneEquals,
    ZoneCompare(bool),
    DateField(i32),
    Read(u32),
    ToDate,
    ToDateBridge,
    ToTime,
    ToDateTime(bool),
    ToInstant,
    Equals,
    Hash,
    Timeline(i32),
    Custom(custom::Op),
    Rules(rules::Method),
    Provider(provider::Method),
    Transition(transitions::Method),
    Rule(transition_rule::Method),
    OffsetValue(offset_values::Method),
    Clock(clock::Method),
}

use Class::*;
use custom::{ADD as CUSTOM_ADD, UNTIL as CUSTOM_UNTIL, WITH as CUSTOM_WITH};
use formatters::FACTORY as LOCALIZED_FACTORY;
use offset_factory::{
    HOURS_MINUTES as OFFSET_HM, HOURS_MINUTES_SECONDS as OFFSET_HMS, TOTAL as OFFSET_TOTAL,
};

impl Method {
    runtime_methods! {
        [pub(super) fn] kind, name, descriptor => Self;
        (Zoned, "parse", "(Ljava/lang/CharSequence;)Ljava/time/ZonedDateTime;") => Self::Parse(false),
        (Zoned, "parse", "(Ljava/lang/CharSequence;Ljava/time/format/DateTimeFormatter;)Ljava/time/ZonedDateTime;") => Self::Parse(true),
        (Zoned, "now", ZONED | "(Ljava/time/ZoneId;)Ljava/time/ZonedDateTime;") => Self::Now(descriptor != ZONED),
        (Zoned, "now", "(Ljava/time/Clock;)Ljava/time/ZonedDateTime;") => Self::NowClock,
        (Zoned, "ofInstant", AT_INSTANT) => Self::AtInstant(false),
        (OffsetDateTime, "ofInstant", "(Ljava/time/Instant;Ljava/time/ZoneId;)Ljava/time/OffsetDateTime;") => Self::AtInstant(false),
        (Zoned, "withZoneSameInstant", "(Ljava/time/ZoneId;)Ljava/time/ZonedDateTime;") => Self::AtInstant(true),
        (Chrono | Zoned | OffsetDateTime | OffsetTime, "format", ZONED_FORMAT) => Self::FormatWith,
        (Zoned, "toString", GET_ID) => Self::Text,
        (Zoned | OffsetDateTime, "hashCode", "()I") => Self::Hash,
        (Zoned | OffsetDateTime, "equals", "(Ljava/lang/Object;)Z") => Self::Equals,
        (OffsetDateTime, "toEpochSecond", TO_EPOCH) => Self::Read(SECONDS),
        (Zoned, "getZone", GET_ZONE) => Self::Read(ZONE),
        (Zoned | OffsetDateTime, "getOffset", GET_OFFSET) => Self::Read(OFFSET),
        (Zoned | OffsetDateTime, "getNano", "()I") => Self::Read(NANOS),
        (Zoned | OffsetDateTime, "getYear", "()I") => Self::DateField(abi::YEAR),
        (Zoned | OffsetDateTime, "getMonthValue", "()I") => Self::DateField(abi::MONTH),
        (Zoned | OffsetDateTime, "getDayOfMonth", "()I") => Self::DateField(abi::DAY),
        (Zoned | OffsetDateTime, "getDayOfYear", "()I") => Self::DateField(abi::DAY_OF_YEAR),
        (Zoned | OffsetDateTime, "getHour", "()I") => Self::DateField(abi::HOUR),
        (Zoned | OffsetDateTime, "getMinute", "()I") => Self::DateField(abi::MINUTE),
        (Zoned | OffsetDateTime, "getSecond", "()I") => Self::DateField(abi::SECOND),
        (Zoned | OffsetDateTime, "toLocalDate", "()Ljava/time/LocalDate;") => Self::ToDate,
        (Zoned, "toLocalDate", "()Ljava/time/chrono/ChronoLocalDate;") => Self::ToDateBridge,
        (Zoned | OffsetDateTime, "toLocalTime", "()Ljava/time/LocalTime;") => Self::ToTime,
        (Zoned | OffsetDateTime, "toLocalDateTime", "()Ljava/time/LocalDateTime;") => Self::ToDateTime(false),
        (Zoned, "toLocalDateTime", "()Ljava/time/chrono/ChronoLocalDateTime;") => Self::ToDateTime(true),
        (OffsetDateTime, "toInstant", TO_INSTANT) => Self::ToInstant,
        (ChronoImpl, "plus", CUSTOM_ADD) => Self::Custom(custom::Op::Add),
        (ChronoImpl, "with", CUSTOM_WITH) => Self::Custom(custom::Op::With),
        (ChronoImpl, "until", CUSTOM_UNTIL) => Self::Custom(custom::Op::Until),
        (ChronoImpl, "toLocalDateTime", "()Ljava/time/chrono/ChronoLocalDateTime;") => Self::Read(0),
        (ChronoImpl, "getOffset", GET_OFFSET) => Self::Read(1),
        (ChronoImpl, "getZone", GET_ZONE) => Self::Read(2),
        (ChronoImpl, "withZoneSameInstant", "(Ljava/time/ZoneId;)Ljava/time/chrono/ChronoZonedDateTime;") => Self::Custom(custom::Op::Instant),
        (ChronoImpl, "withZoneSameLocal", "(Ljava/time/ZoneId;)Ljava/time/chrono/ChronoZonedDateTime;") => Self::Custom(custom::Op::Local),
        (ChronoImpl, "withEarlierOffsetAtOverlap" | "withLaterOffsetAtOverlap", "()Ljava/time/chrono/ChronoZonedDateTime;") => Self::Custom(custom::Op::Overlap(name == "withLaterOffsetAtOverlap")),
        (ChronoImpl, "isSupported", "(Ljava/time/temporal/TemporalField;)Z") => Self::Custom(custom::Op::Supports),
        (ChronoImpl, "toString", GET_ID) => Self::Custom(custom::Op::Text),
        (ChronoImpl, "hashCode", "()I") => Self::Custom(custom::Op::Hash),
        (ChronoImpl, "equals", "(Ljava/lang/Object;)Z") => Self::Custom(custom::Op::Equals),
        (Chrono, "getZone", GET_ZONE) => Self::Abstract,
        (Chrono, "getOffset", GET_OFFSET) => Self::Abstract,
        (Chrono, "toLocalDateTime", "()Ljava/time/chrono/ChronoLocalDateTime;") => Self::Abstract,
        (Chrono, "isEqual", CHRONO_COMPARE) => Self::Timeline(0),
        (Chrono, "isBefore", CHRONO_COMPARE) => Self::Timeline(-1),
        (Chrono, "isAfter", CHRONO_COMPARE) => Self::Timeline(1),
        (Formatter, "format", FORMAT) => Self::Format,
        (Formatter, "formatTo", "(Ljava/time/temporal/TemporalAccessor;Ljava/lang/Appendable;)V") => Self::FormatTo,
        (Formatter, "ofPattern", "(Ljava/lang/String;)Ljava/time/format/DateTimeFormatter;") => Self::Pattern(false),
        (Formatter, "ofPattern", "(Ljava/lang/String;Ljava/util/Locale;)Ljava/time/format/DateTimeFormatter;") => Self::Pattern(true),
        (Chronology, "getId" | "getCalendarType", GET_ID) => Self::Abstract,
        (Chronology, "isLeapYear", "(J)Z") => Self::Abstract,
        (IsoChronology, "getId" | "toString", GET_ID) => Self::IsoName("ISO"),
        (IsoChronology, "getCalendarType", GET_ID) => Self::IsoName("iso8601"),
        (IsoChronology, "isLeapYear", "(J)Z") => Self::IsoLeap,
        (Chrono, "getChronology", "()Ljava/time/chrono/Chronology;") => Self::DateChronology,
        (Chronology, "getDisplayName", DISPLAY_NAME) => Self::Display,
        (TextStyle, "values", "()[Ljava/time/format/TextStyle;") => Self::EnumValues,
        (TextStyle, "valueOf", "(Ljava/lang/String;)Ljava/time/format/TextStyle;") => Self::EnumValueOf,
        (TextStyle, "isStandalone", "()Z") => Self::Standalone,
        (TextStyle, "asNormal" | "asStandalone", "()Ljava/time/format/TextStyle;") => Self::TextVariant(name=="asStandalone"),
        (FormatStyle, "values", "()[Ljava/time/format/FormatStyle;") => Self::EnumValues,
        (FormatStyle, "valueOf", "(Ljava/lang/String;)Ljava/time/format/FormatStyle;") => Self::EnumValueOf,
        (Formatter, "ofLocalizedDate", LOCALIZED_FACTORY) => Self::Localized(formatters::Localized::Date),
        (Formatter, "ofLocalizedTime", LOCALIZED_FACTORY) => Self::Localized(formatters::Localized::Time),
        (Formatter, "ofLocalizedDateTime", LOCALIZED_FACTORY) => Self::Localized(formatters::Localized::Both),
        (Formatter, "ofLocalizedDateTime", "(Ljava/time/format/FormatStyle;Ljava/time/format/FormatStyle;)Ljava/time/format/DateTimeFormatter;") => Self::Localized(formatters::Localized::Pair),
        (FormatterBuilder,"getLocalizedDateTimePattern","(Ljava/time/format/FormatStyle;Ljava/time/format/FormatStyle;Ljava/time/chrono/Chronology;Ljava/util/Locale;)Ljava/lang/String;") => Self::Localized(formatters::Localized::Pattern),
        (SignStyle, "values", "()[Ljava/time/format/SignStyle;") => Self::EnumValues,
        (TimeDefinition, "values", "()[Ljava/time/zone/ZoneOffsetTransitionRule$TimeDefinition;") => Self::EnumValues,
        (TimeDefinition, "valueOf", "(Ljava/lang/String;)Ljava/time/zone/ZoneOffsetTransitionRule$TimeDefinition;") => Self::EnumValueOf,
        (ResolverStyle, "values", "()[Ljava/time/format/ResolverStyle;") => Self::EnumValues,
        (SignStyle, "valueOf", "(Ljava/lang/String;)Ljava/time/format/SignStyle;") => Self::EnumValueOf,
        (ResolverStyle, "valueOf", "(Ljava/lang/String;)Ljava/time/format/ResolverStyle;") => Self::EnumValueOf,
        (Formatter, "withResolverStyle", "(Ljava/time/format/ResolverStyle;)Ljava/time/format/DateTimeFormatter;") => Self::Resolver(true),
        (Formatter, "getResolverStyle", "()Ljava/time/format/ResolverStyle;") => Self::Resolver(false),
        (Formatter, "withChronology", "(Ljava/time/chrono/Chronology;)Ljava/time/format/DateTimeFormatter;") => Self::FormatChronology(true),
        (Formatter, "getChronology", "()Ljava/time/chrono/Chronology;") => Self::FormatChronology(false),
        (Formatter, "withZone", "(Ljava/time/ZoneId;)Ljava/time/format/DateTimeFormatter;") => Self::FormatZone(true),
        (Formatter, "getZone", GET_ZONE) => Self::FormatZone(false),
        (Formatter, "withLocale", "(Ljava/util/Locale;)Ljava/time/format/DateTimeFormatter;") => Self::WithLocale,
        (Formatter, "getLocale", "()Ljava/util/Locale;") => Self::FormatLocale,
        (ZoneRegion | ZoneOffset, "writeReplace", "()Ljava/lang/Object;") => Self::ZoneReplace,
        (ZoneId, "of", "(Ljava/lang/String;Z)Ljava/time/ZoneId;") => Self::ZoneOfChecked,
        (ZoneId, "of", "(Ljava/lang/String;)Ljava/time/ZoneId;") => Self::ZoneOf(false),
        (ZoneId, "of", "(Ljava/lang/String;Ljava/util/Map;)Ljava/time/ZoneId;") => Self::ZoneOfAlias,
        (ZoneOffset, "of", "(Ljava/lang/String;)Ljava/time/ZoneOffset;") => Self::ZoneOf(true),
        (ZoneOffset, "ofTotalSeconds", OFFSET_TOTAL) => Self::OffsetOfSeconds,
        (ZoneOffset, "ofHours", OFFSET_TOTAL) => Self::OffsetOfParts(1),
        (ZoneOffset, "ofHoursMinutes", OFFSET_HM) => Self::OffsetOfParts(2),
        (ZoneOffset, "ofHoursMinutesSeconds", OFFSET_HMS) => Self::OffsetOfParts(3),
        (ZoneId, "getAvailableZoneIds", "()Ljava/util/Set;") => Self::AvailableZones,
        (ZoneId, "getId", GET_ID) => Self::Abstract,
        (ZoneId, "getRules", GET_RULES) => Self::Abstract,
        (ZoneRegion | ZoneOffset, "getId", GET_ID) => Self::Id(kind),
        (ZoneId | ZoneOffset, "toString", GET_ID) => Self::ZoneText,
        (ZoneId | ZoneOffset, "hashCode", "()I") => Self::ZoneHash(kind == ZoneOffset),
        (ZoneId | ZoneOffset, "equals", "(Ljava/lang/Object;)Z") => Self::ZoneEquals,
        (ZoneOffset, "getTotalSeconds", "()I") => Self::OffsetSeconds,
        (ZoneOffset, "compareTo", "(Ljava/time/ZoneOffset;)I") => Self::ZoneCompare(false),
        (ZoneOffset, "compareTo", "(Ljava/lang/Object;)I") => Self::ZoneCompare(true),
    }

    pub(super) fn find(class: Class, name: &str, descriptor: &str) -> Option<Self> {
        Self::operation(class, name, descriptor)
            .or_else(|| chronology::Method::find(class, name, descriptor).map(Self::Calendar))
            .or_else(|| ordering::Method::operation(class, name, descriptor).map(Self::Ordering))
            .or_else(|| adjust::Method::operation(class, name, descriptor).map(Self::Adjust))
            .or_else(|| {
                arithmetic::Method::operation(class, name, descriptor).map(Self::Arithmetic)
            })
            .or_else(|| transition_rule::Method::operation(class, name, descriptor).map(Self::Rule))
            .or_else(|| provider::Method::operation(class, name, descriptor).map(Self::Provider))
            .or_else(|| rules::Method::operation(class, name, descriptor).map(Self::Rules))
            .or_else(|| {
                transitions::Method::operation(class, name, descriptor).map(Self::Transition)
            })
            .or_else(|| {
                offset_values::Method::operation(class, name, descriptor).map(Self::OffsetValue)
            })
            .or_else(|| clock::Method::operation(class, name, descriptor).map(Self::Clock))
            .or_else(|| parsed::Method::operation(class, name, descriptor).map(Self::Parsed))
            .or_else(|| decimal::Method::operation(class, name, descriptor).map(Self::Decimal))
            .or_else(|| adapters::Method::operation(class,name,descriptor).map(Self::Adapter))
            .or_else(|| builder::Method::operation(class, name, descriptor).map(Self::Builder))
    }

    pub(super) fn signatures(class: Class) -> impl Iterator<Item = (&'static str, &'static str)> {
        Self::operation_signatures(class)
            .chain(chronology::Method::signatures(class))
            .chain(ordering::Method::operation_signatures(class))
            .chain(adjust::Method::operation_signatures(class))
            .chain(arithmetic::Method::operation_signatures(class))
            .chain(provider::Method::operation_signatures(class))
            .chain(rules::Method::operation_signatures(class))
            .chain(transitions::Method::operation_signatures(class))
            .chain(transition_rule::Method::operation_signatures(class))
            .chain(offset_values::Method::operation_signatures(class))
            .chain(clock::Method::operation_signatures(class))
            .chain(parsed::Method::operation_signatures(class))
            .chain(decimal::Method::operation_signatures(class))
            .chain(adapters::Method::operation_signatures(class))
            .chain(builder::Method::operation_signatures(class))
    }

    pub fn since(self) -> u16 {
        if matches!(self, Self::Adapter(adapters::Method::Localized)) { return 10; }
        if matches!(self, Self::Builder(builder::Method::Skeleton(_) | builder::Method::Directive(13, _))) {
            19
        } else if matches!(self, Self::Builder(builder::Method::Directive(11, _))) {
            16
        } else if matches!(self, Self::Builder(builder::Method::Directive(10, _))) {
            9
        } else if matches!(self, Self::Calendar(chronology::Method::IsoBased)) {
            19
        } else if matches!(
            self,
            Self::Clock(clock::Method::TickSystem(1_000_000))
                | Self::OffsetValue(offset_values::Method::TimeEpoch)
                | Self::Calendar(chronology::Method::Epoch | chronology::Method::EraEpoch)
        ) {
            9
        } else {
            8
        }
    }

    pub fn access(self) -> u16 {
        if matches!(self, Self::Adapter(adapters::Method::Best | adapters::Method::With(true))) {
            return PUBLIC | crate::java::classfile::VARARGS;
        }
        if let Self::Decimal(method) = self { return method.access(); }
        if let Self::Calendar(method) = self {
            return method.access();
        }
        if let Self::Ordering(method) = self {
            return method.access();
        }
        if let Self::ZoneReplace = self {
            return crate::java::classfile::PRIVATE;
        }
        if let Self::ZoneOfChecked = self {
            return STATIC;
        }
        if let Self::Adjust(method) = self {
            return method.access();
        }
        if let Self::Arithmetic(method) = self {
            return method.access();
        }
        if let Self::Provider(method) = self { return method.access(); }
        if let Self::Rules(method) = self {
            return method.access();
        }
        if let Self::Rule(method) = self { return method.access(); }
        if let Self::Transition(method) = self {
            return method.access();
        }
        if let Self::OffsetValue(method) = self {
            return method.access();
        }
        if let Self::Clock(method) = self {
            return method.access();
        }
        if let Self::Parsed(method) = self {
            return method.access();
        }
        PUBLIC
            | match self {
                Self::Localized(_)
                | Self::Builder(builder::Method::Skeleton(_))
                | Self::EnumValues
                | Self::EnumValueOf
                | Self::Parse(_)
                | Self::Now(_)
                | Self::NowClock
                | Self::AtInstant(false)
                | Self::Pattern(_)
                | Self::ZoneOf(_)
                | Self::ZoneOfAlias
                | Self::AvailableZones
                | Self::OffsetOfSeconds
                | Self::OffsetOfParts(_) => STATIC,
                Self::Abstract => ABSTRACT,
                Self::ToDateBridge | Self::ToDateTime(true) | Self::ZoneCompare(true) => {
                    BRIDGE | SYNTHETIC
                }
                _ => 0,
            }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        kind: Class,
        class: u32,
        linker: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        let mut locals = Vec::new();
        match self {
            Self::Calendar(method) => method.emit(kind, class, linker, &mut locals, &mut code)?,
            Self::Custom(op) => locals = custom::emit(op, class, linker, &mut code)?,
            Self::Ordering(method) => locals = method.emit(kind, class, linker, &mut code)?,
            Self::Adjust(method) => locals = method.emit(kind, class, linker, &mut code)?,
            Self::Arithmetic(method) => locals = method.emit(kind, class, linker, &mut code)?,
            Self::Provider(method) => locals = method.emit(class, linker, &mut code)?,
            Self::Rules(method) => locals = method.emit(class, linker, &mut code)?,
            Self::Rule(method) => locals = method.emit(class, linker, &mut code)?,
            Self::Transition(method) => locals = method.emit(class, linker, &mut code)?,
            Self::OffsetValue(method) => locals = method.emit(class, linker, &mut code)?,
            Self::Clock(method) => locals = method.emit(kind, class, linker, &mut code)?,
            Self::Parsed(method) => locals = method.emit(class, linker, &mut code)?,
            Self::Decimal(method) => locals = method.emit(class, linker, &mut code)?,
            Self::Adapter(method) => locals = method.emit(class,linker,&mut code)?,
            Self::Builder(method) => locals = method.emit(class, linker, &mut code)?,
            Self::Abstract => code.push(W::Unreachable),
            Self::Parse(formatter) => {
                let zoned = linker.builtin_instance(Zoned.builtin());
                parse(formatter, zoned, linker, &mut locals, &mut code)?;
            }
            Self::Now(zoned) => {
                if zoned {
                    require_nonnull(0, "zone", linker, &mut code);
                } else {
                    let zone = instant::static_call(
                        0,
                        ZoneId.builtin(),
                        "systemDefault",
                        GET_ZONE,
                        linker,
                    )?;
                    code.extend([W::Call(zone), W::LocalSet(0)]);
                    locals.push(PAYLOAD);
                }
                let now = instant::static_call(0, Builtin::Instant, "now", TO_INSTANT, linker)?;
                let convert =
                    instant::static_call(0, Zoned.builtin(), "ofInstant", AT_INSTANT, linker)?;
                code.extend([W::Call(now), W::LocalGet(0), W::Call(convert)]);
            }
            Self::NowClock => {
                require_nonnull(0, "clock", linker, &mut code);
                let instant = virtual_call(Clock.builtin(), "instant", TO_INSTANT, linker)?;
                let zone = virtual_call(Clock.builtin(), "getZone", GET_ZONE, linker)?;
                let convert =
                    instant::static_call(0, Zoned.builtin(), "ofInstant", AT_INSTANT, linker)?;
                code.extend([
                    W::LocalGet(0),
                    W::Call(instant),
                    W::LocalGet(0),
                    W::Call(zone),
                    W::Call(convert),
                ]);
            }
            Self::AtInstant(instance) => {
                let value = linker.builtin_instance(kind.builtin());
                at_instant(
                    instance,
                    kind == Zoned,
                    value,
                    linker,
                    &mut locals,
                    &mut code,
                )?;
            }
            Self::Format => format(class, linker, &mut locals, &mut code)?,
            Self::FormatTo => {
                locals.extend([PAYLOAD, ValType::I32]);
                format_to(class, linker, &mut locals, &mut code)?;
            }
            Self::Pattern(locale) => {
                formatters::of_pattern(locale, linker, &mut locals, &mut code)?
            }
            Self::FormatZone(set) => {
                formatters::override_value(false, set, class, linker, &mut code)?
            }
            Self::Localized(style) => locals = style.emit(linker, &mut code)?,
            Self::Display => {
                locals.extend([ValType::I32, PAYLOAD]);
                require_nonnull(1, "textStyle", linker, &mut code);
                require_nonnull(2, "locale", linker, &mut code);
                chronology::display_label(linker, &mut code)?;
                display_name(Chronology.builtin(), linker, &mut code)?;
            }
            Self::Standalone => {
                field(class, 1, 0, &mut code);
                code.extend([W::I32Const(1), W::I32And]);
            }
            Self::TextVariant(standalone) => {
                code.push(W::Call(linker.initialize(class)));
                for (i, pair) in abi::TEXT_STYLES.chunks_exact(2).enumerate() {
                    let target =
                        linker.object_constant(TextStyle.builtin(), pair[usize::from(standalone)]);
                    field(class, 1, 0, &mut code);
                    code.extend([
                        W::I32Const(1),
                        W::I32ShrU,
                        W::I32Const(i as i32),
                        W::I32Eq,
                        W::If(BlockType::Empty),
                        W::GlobalGet(target.index),
                        W::Return,
                        W::End,
                    ]);
                }
                code.push(W::Unreachable);
            }
            Self::EnumValues => super::enums::values(kind.builtin(), linker, &mut code)?,
            Self::EnumValueOf => super::enums::value_of(kind.builtin(), linker, &mut code),
            Self::Resolver(set) => formatters::resolver(set, class, linker, &mut code),
            Self::FormatChronology(set) => {
                formatters::override_value(true, set, class, linker, &mut code)?
            }
            Self::DateChronology => date_chronology(Chrono.builtin(), linker, &mut code)?,
            Self::IsoName(name) => code.push(W::Call(concat::word(name, linker))),
            Self::IsoLeap => code.extend([
                W::LocalGet(1),
                W::Call(instant::static_call(
                    class,
                    local_date::Class::Year.builtin(),
                    "isLeap",
                    "(J)Z",
                    linker,
                )?),
            ]),
            Self::WithLocale => formatters::with_locale(class, linker, &mut code)?,
            Self::FormatLocale => formatters::locale(class, linker, &mut code),
            Self::FormatWith => {
                require_nonnull(1, "formatter", linker, &mut code);
                code.extend([
                    W::LocalGet(1),
                    W::LocalGet(0),
                    W::Call(virtual_call(Formatter.builtin(), "format", FORMAT, linker)?),
                ]);
            }
            Self::Text => {
                formatter_input(W::I32Const(abi::TO_STRING), class, 0, linker, &mut code)?;
                render(1, 2, linker, &mut locals, &mut code);
            }
            Self::ZoneReplace => {
                let proxy = Builtin::Serialization(super::resource::serialization::Class::TimeProxy);
                code.extend([W::LocalGet(0), W::StructNew(linker.builtin_instance(proxy))]);
            }
            Self::ZoneOfChecked => zone_of(false, true, linker, &mut locals, &mut code)?,
            Self::ZoneOf(offset_only) => zone_of(offset_only, false, linker, &mut locals, &mut code)?,
            Self::AvailableZones => {
                let set = Builtin::Collections(super::collections::Class::HashSet);
                let ty = linker.builtin_instance(set);
                let init = linker
                    .construct(
                        class,
                        &crate::java::classfile::MethodRef {
                            class: set.name().into(),
                            name: "<init>".into(),
                            descriptor: "(Ljava/util/Collection;)V".into(),
                        },
                        ty,
                        ty,
                    )?
                    .expect("HashSet copy constructor");
                locals.push(PAYLOAD);
                code.extend([W::StructNewDefault(ty), W::LocalTee(0)]);
                super::legacy_time_zone::available_ids(
                    crate::wasm::archive_runtime::legacy_time_zone::REGION_IDS,
                    linker,
                    &mut code,
                )?;
                code.extend([
                    W::Call(instant::static_call(
                        class,
                        Builtin::Streams(super::streams::Class::Arrays),
                        "asList",
                        "([Ljava/lang/Object;)Ljava/util/List;",
                        linker,
                    )?),
                    W::Call(init),
                ]);
                provider::add_ids(linker, &mut code)?;
                code.push(W::LocalGet(0));
            }
            Self::ZoneOfAlias => {
                short_ids::resolve(class, linker, &mut code)?;
                locals.push(PAYLOAD);
            }
            Self::OffsetOfSeconds => locals = offset_factory::seconds(linker, &mut code)?,
            Self::OffsetOfParts(count) => locals = offset_factory::parts(count, linker, &mut code)?,
            Self::Id(ZoneRegion) => field(class, ID, 0, &mut code),
            Self::Id(_) => {
                empty_chars(linker, &mut code)?;
                code.extend([W::I32Const(abi::OFFSET_ID), W::I64Const(0), W::I32Const(0)]);
                field(class, TOTAL_SECONDS, 0, &mut code);
                code.push(W::RefNull(ARRAY_HEAP));
                render(1, 2, linker, &mut locals, &mut code);
            }
            Self::ZoneText => code.extend([W::LocalGet(0), W::Call(zone_id_call(linker)?)]),
            Self::OffsetSeconds | Self::ZoneHash(true) => field(class, TOTAL_SECONDS, 0, &mut code),
            Self::ZoneHash(false) => code.extend([
                W::LocalGet(0),
                W::Call(zone_id_call(linker)?),
                W::Call(virtual_call(Builtin::String, "hashCode", "()I", linker)?),
            ]),
            Self::ZoneEquals => zone_equals(kind, linker, &mut code)?,
            Self::ZoneCompare(bridge) => {
                if bridge {
                    code.push(W::LocalGet(1));
                    linker.checked_cast(class, 1, &mut code);
                    code.push(W::Drop);
                }
                super::documents::nonnull(1, linker, &mut code);
                field(class, TOTAL_SECONDS, 1, &mut code);
                field(class, TOTAL_SECONDS, 0, &mut code);
                code.push(W::I32Sub);
            }
            Self::Read(index) => field(class, index, 0, &mut code),
            Self::DateField(index) => {
                zoned_field(index, class, 0, linker, &mut code);
                code.push(W::I32WrapI64);
            }
            Self::ToDate | Self::ToTime if kind == OffsetDateTime => {
                let (name, descriptor) = if matches!(self, Self::ToDate) {
                    ("toLocalDate", "()Ljava/time/LocalDate;")
                } else {
                    ("toLocalTime", "()Ljava/time/LocalTime;")
                };
                field(class, OFFSET_LOCAL, 0, &mut code);
                code.push(W::Call(virtual_call(Builtin::LocalDateTime, name, descriptor, linker)?));
            }
            Self::ToDateTime(_) if kind == OffsetDateTime => field(class, OFFSET_LOCAL, 0, &mut code),
            Self::ToDate | Self::ToDateBridge => {
                zoned_field(abi::EPOCH_DAY, class, 0, linker, &mut code);
                code.push(W::StructNew(
                    linker.builtin_instance(Builtin::LocalDate(local_date::Class::Date)),
                ));
            }
            Self::ToTime => {
                zoned_field(abi::SECOND_OF_DAY, class, 0, linker, &mut code);
                code.extend([W::I64Const(local_time::NANO), W::I64Mul]);
                field(class, NANOS, 0, &mut code);
                code.extend([
                    W::I64ExtendI32U,
                    W::I64Add,
                    W::StructNew(linker.builtin_instance(Builtin::LocalTime)),
                ]);
            }
            Self::ToDateTime(_) => {
                let date = virtual_call(
                    kind.builtin(),
                    "toLocalDate",
                    "()Ljava/time/LocalDate;",
                    linker,
                )?;
                let time = virtual_call(
                    kind.builtin(),
                    "toLocalTime",
                    "()Ljava/time/LocalTime;",
                    linker,
                )?;
                code.extend([
                    W::LocalGet(0),
                    W::Call(date),
                    W::LocalGet(0),
                    W::Call(time),
                    W::Call(local_date_time::compose(linker)?),
                ]);
            }
            Self::ToInstant => {
                field(class, SECONDS, 0, &mut code);
                field(class, NANOS, 0, &mut code);
                code.push(W::StructNew(linker.builtin_instance(Builtin::Instant)));
            }
            Self::Equals => zoned_equals(kind == Zoned, class, linker, &mut code)?,
            Self::Hash => {
                zoned_field(abi::LOCAL_HASH, class, 0, linker, &mut code);
                code.push(W::I32WrapI64);
                offset_value(class, 0, linker, &mut code);
                code.push(W::I32Xor);
                if kind == Zoned {
                    field(class, ZONE, 0, &mut code);
                    code.extend([
                        W::Call(virtual_call(ZoneId.builtin(), "hashCode", "()I", linker)?),
                        W::I32Const(3),
                        W::I32Rotl,
                        W::I32Xor,
                    ]);
                }
            }
            Self::Timeline(order) => timeline(order, linker, &mut locals, &mut code)?,
        }
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}

pub(super) const DISPLAY_NAME: &str =
    "(Ljava/time/format/TextStyle;Ljava/util/Locale;)Ljava/lang/String;";

pub(super) fn display_name<R: Read + Seek>(
    owner: Builtin,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let kind = match owner {
        Builtin::LocalDate(local_date::Class::Era) => abi::TEXT_ERA,
        Builtin::LocalDate(local_date::Class::JapaneseEra) => abi::TEXT_JAPANESE,
        Builtin::LocalDate(local_date::Class::MinguoEra) => abi::TEXT_MINGUO,
        Builtin::LocalDate(local_date::Class::ThaiBuddhistEra) => abi::TEXT_THAI,
        Builtin::LocalDate(local_date::Class::HijrahEra) => abi::TEXT_HIJRAH,
        Builtin::LocalDate(local_date::Class::Month) => abi::TEXT_MONTH,
        Builtin::LocalDate(local_date::Class::DayOfWeek) => abi::TEXT_DAY,
        _ => abi::TEXT_ISO,
    };
    if owner != Chronology.builtin() {
        require_nonnull(1, "textStyle", linker, code);
        require_nonnull(2, "locale", linker, code);
    }
    let locale = linker
        .classes
        .load_builtin(Builtin::Collections(super::collections::Class::Locale));
    code.extend([W::LocalGet(2), cast(locale)]);
    empty_chars(linker, code)?;
    code.push(W::I32Const(i32::from(linker.classes.target_release())));
    code.push(if owner == Chronology.builtin() {
        W::LocalGet(3)
    } else {
        W::I32Const(kind)
    });
    field(linker.classes.load_builtin(TextStyle.builtin()), 1, 1, code);
    if kind == abi::TEXT_ISO {
        code.push(W::I32Const(0));
    } else {
        code.extend([
            W::LocalGet(0),
            W::Call(virtual_call(owner, "getValue", "()I", linker)?),
        ]);
    }
    code.extend([
        W::Call(linker.import(Import::TimeDisplayName)),
        W::StructNew(linker.runtime_string()),
    ]);
    Ok(())
}

pub(super) fn require_nonnull<R: Read + Seek>(
    local: u32,
    label: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.extend([W::LocalGet(local), W::RefIsNull, W::If(BlockType::Empty)]);
    throw_message(
        Builtin::NullPointerException,
        concat::word(label, linker),
        linker,
        code,
    );
    code.push(W::End);
}

fn throw_message<R: Read + Seek>(
    error: Builtin,
    text: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.extend(exceptions::new_throwable(
        linker.exception(error),
        W::RefNull(NULL_REF),
        W::Call(text),
        false,
    ));
    code.push(W::Throw(TAG));
}

fn empty_chars<R: Read + Seek>(linker: &mut Linker<R>, code: &mut Vec<W<'static>>) -> Result<()> {
    let chars = linker.classes.load("[C")?;
    code.extend([W::ArrayNewFixed {
        array_type_index: chars,
        array_size: 0,
    }]);
    Ok(())
}

fn offset_value<R: Read + Seek>(
    class: u32,
    local: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let offset = linker.classes.load_builtin(ZoneOffset.builtin());
    field(class, OFFSET, local, code);
    code.extend([
        cast(offset),
        W::StructGet {
            struct_type_index: offset,
            field_index: TOTAL_SECONDS,
        },
    ]);
}

fn zoned_field<R: Read + Seek>(
    op: i32,
    class: u32,
    local: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.push(W::I32Const(op));
    field(class, SECONDS, local, code);
    field(class, NANOS, local, code);
    offset_value(class, local, linker, code);
    code.push(W::Call(linker.import(Import::ZonedField)));
}

fn zone_id_call<R: Read + Seek>(linker: &mut Linker<R>) -> Result<u32> {
    virtual_call(ZoneId.builtin(), "getId", GET_ID, linker)
}

fn zone_equals<R: Read + Seek>(
    kind: Class,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let zone = linker.classes.load_builtin(if kind == ZoneOffset {
        ZoneOffset.builtin()
    } else {
        ZoneId.builtin()
    });
    let get_id = zone_id_call(linker)?;
    code.extend([
        W::LocalGet(1),
        W::RefTestNonNull(HeapType::Concrete(zone)),
        W::If(BlockType::Result(ValType::I32)),
        W::LocalGet(0),
        W::Call(get_id),
        W::LocalGet(1),
        W::Call(get_id),
        W::Call(virtual_call(
            Builtin::String,
            "equals",
            "(Ljava/lang/Object;)Z",
            linker,
        )?),
        W::Else,
        W::I32Const(0),
        W::End,
    ]);
    Ok(())
}

fn zoned_equals<R: Read + Seek>(
    with_zone: bool,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.extend([
        W::LocalGet(1),
        W::RefTestNonNull(HeapType::Concrete(class)),
        W::If(BlockType::Result(ValType::I32)),
    ]);
    field(class, SECONDS, 0, code);
    field(class, SECONDS, 1, code);
    code.push(W::I64Eq);
    field(class, NANOS, 0, code);
    field(class, NANOS, 1, code);
    code.extend([W::I32Eq, W::I32And]);
    offset_value(class, 0, linker, code);
    offset_value(class, 1, linker, code);
    code.extend([W::I32Eq, W::I32And]);
    if with_zone {
        field(class, ZONE, 0, code);
        field(class, ZONE, 1, code);
        code.push(W::Call(virtual_call(
            ZoneId.builtin(),
            "equals",
            "(Ljava/lang/Object;)Z",
            linker,
        )?));
        code.push(W::I32And);
    }
    code.extend([W::Else, W::I32Const(0), W::End]);
    Ok(())
}

fn timeline<R: Read + Seek>(
    order: i32,
    linker: &mut Linker<R>,
    locals: &mut Vec<ValType>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    require_nonnull(1, "other", linker, code);
    let epoch = virtual_call(Chrono.builtin(), "toEpochSecond", TO_EPOCH, linker)?;
    let a = 2;
    let b = 3;
    locals.extend([ValType::I64, ValType::I64]);
    code.extend([
        W::LocalGet(0),
        W::Call(epoch),
        W::LocalTee(a),
        W::LocalGet(1),
        W::Call(epoch),
        W::LocalTee(b),
        W::I64Eq,
        W::If(BlockType::Result(ValType::I32)),
    ]);
    ordering::nano(Chrono.builtin(), 0, linker, code)?;
    ordering::nano(Chrono.builtin(), 1, linker, code)?;
    code.extend([
        if order == 0 {
            W::I32Eq
        } else if order < 0 {
            W::I32LtS
        } else {
            W::I32GtS
        },
        W::Else,
        W::LocalGet(a),
        W::LocalGet(b),
        if order == 0 {
            W::I64Eq
        } else if order < 0 {
            W::I64LtS
        } else {
            W::I64GtS
        },
        W::End,
    ]);
    Ok(())
}

pub(super) fn partial_from<R: Read + Seek>(
    target: Builtin,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    use local_date::Class::{Month, MonthDay, Year, YearMonth};
    require_nonnull(0, "temporal", linker, code);
    code.extend([
        W::LocalGet(0),
        W::RefTestNonNull(HeapType::Concrete(class)),
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::Return,
        W::End,
    ]);
    // Convert non-ISO dates by epoch day before reading calendar fields.
    exceptions::open_catch(code);
    code.extend([
        W::LocalGet(0),
        W::Call(instant::static_call(
            class,
            Chronology.builtin(),
            "from",
            "(Ljava/time/temporal/TemporalAccessor;)Ljava/time/chrono/Chronology;",
            linker,
        )?),
    ]);
    iso(linker, code);
    code.extend([
        W::RefEq,
        W::If(BlockType::Result(PAYLOAD)),
        W::LocalGet(0),
        W::Else,
        W::LocalGet(0),
        W::Call(instant::static_call(
            class,
            local_date::Class::Date.builtin(),
            "from",
            "(Ljava/time/temporal/TemporalAccessor;)Ljava/time/LocalDate;",
            linker,
        )?),
        W::End,
        W::LocalSet(1),
    ]);
    let fields: &[&str] = match target {
        Builtin::LocalDate(Month) => &["MONTH_OF_YEAR"],
        Builtin::LocalDate(Year) => &["YEAR"],
        Builtin::LocalDate(YearMonth) => &["YEAR", "MONTH_OF_YEAR"],
        Builtin::LocalDate(MonthDay) => &["MONTH_OF_YEAR", "DAY_OF_MONTH"],
        _ => unreachable!(),
    };
    let get = virtual_call(
        Builtin::Temporal(temporal::Class::Accessor),
        "get",
        "(Ljava/time/temporal/TemporalField;)I",
        linker,
    )?;
    for field in fields {
        let value = linker.object_constant(Builtin::ChronoField, field);
        code.extend([
            W::Call(linker.initialize(value.owner)),
            W::LocalGet(1),
            W::GlobalGet(value.index),
            W::Call(get),
        ]);
    }
    let descriptor = format!("({})L{};", "I".repeat(fields.len()), target.name());
    code.push(W::Call(instant::static_call(
        class,
        target,
        "of",
        &descriptor,
        linker,
    )?));
    code.push(W::Return);
    super::local_time::close_from_catch(target, linker, code)
}

pub(super) fn parse_formatted<R: Read + Seek>(
    target: Builtin,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    require_nonnull(1, "formatter", linker, code);
    code.extend([
        W::LocalGet(1),
        W::LocalGet(0),
        W::Call(virtual_call(
            Formatter.builtin(),
            "parse",
            "(Ljava/lang/CharSequence;)Ljava/time/temporal/TemporalAccessor;",
            linker,
        )?),
        W::LocalSet(2),
    ]);
    // Only conversion errors need wrapping. Parser failures already have a position.
    exceptions::open_catch(code);
    let descriptor = format!("(Ljava/time/temporal/TemporalAccessor;)L{};", target.name());
    code.extend([
        W::LocalGet(2),
        W::Call(instant::static_call(
            class,
            target,
            "from",
            &descriptor,
            linker,
        )?),
    ]);
    code.push(W::Return);
    exceptions::close_catch(code);
    code.extend([
        W::LocalTee(2),
        W::RefTestNonNull(HeapType::Concrete(
            linker.exception(Builtin::RuntimeException),
        )),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(2),
        W::Throw(TAG),
        W::End,
    ]);
    temporal::string_from_sequence(0, linker, code)?;
    code.extend([
        W::LocalSet(0),
        W::Call(concat::word("Text '", linker)),
        W::LocalGet(0),
        W::Call(concat::word("' could not be parsed: ", linker)),
        W::LocalGet(2),
        W::Call(virtual_call(
            Builtin::Throwable,
            "getMessage",
            "()Ljava/lang/String;",
            linker,
        )?),
        W::Call(linker.concatenate_strings(4)),
        W::LocalSet(1),
    ]);
    temporal::throw_parse_error(
        linker.exception(Builtin::DateTimeParseException),
        W::LocalGet(1),
        W::LocalGet(0),
        W::I32Const(0),
        W::LocalGet(2),
        code,
    );
    Ok(vec![PAYLOAD])
}

fn parse<R: Read + Seek>(
    with_formatter: bool,
    class: u32,
    linker: &mut Linker<R>,
    locals: &mut Vec<ValType>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    if with_formatter {
        require_nonnull(1, "formatter", linker, code);
    }
    require_nonnull(0, "text", linker, code);
    let text = if with_formatter { 2 } else { 1 };
    let seconds = text + 1;
    let nanos = text + 2;
    let offset = text + 3;
    let index = text + 4;
    let region = text + 5;
    let message = text + 6;
    let cause = text + 7;
    let offset_object = text + 8;
    let zone = text + 9;
    locals.extend([
        PAYLOAD,
        ValType::I64,
        ValType::I32,
        ValType::I32,
        ValType::I32,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
    ]);
    let string = linker.runtime_string();
    temporal::string_from_sequence(0, linker, code)?;
    code.push(W::LocalSet(text));
    let cursor = text + 10;
    if with_formatter {
        locals.push(ValType::Ref(wasm_encoder::RefType::EXTERNREF));
        code.extend([W::Block(BlockType::Empty), W::Loop(BlockType::Empty)]);
    }
    field(string, 0, text, code);
    code.push(W::RefCastNonNull(ARRAY_HEAP));
    if with_formatter {
        formatters::parse_input(1, None, linker, code)?;
    } else {
        code.push(W::I32Const(abi::ISO_ZONED));
    }
    code.push(W::I32Const(i32::from(linker.classes.target_release())));
    if with_formatter {
        code.extend([
            W::LocalGet(cursor),
            W::LocalGet(seconds),
            W::Call(linker.import(Import::ZonedPatternParse)),
            W::LocalSet(cursor),
        ]);
    } else {
        code.push(W::Call(linker.import(Import::ZonedParse)));
    }
    code.extend([
        W::LocalSet(cause),
        W::LocalSet(message),
        W::LocalSet(region),
        W::LocalSet(index),
        W::LocalSet(offset),
        W::LocalSet(nanos),
        W::LocalSet(seconds),
    ]);
    if with_formatter {
        code.extend([W::LocalGet(cursor), W::RefIsNull, W::BrIf(1)]);
        let formatter = linker.classes.load_builtin(Formatter.builtin());
        code.push(W::Block(BlockType::Empty));
        exceptions::open_catch(code);
        fields::base_day(formatter, 1, index, linker, code)?;
        code.extend([W::LocalSet(seconds), W::Br(2)]);
        parsed::close_parse_catch(text, cause, message, linker, code)?;
        code.extend([W::End, W::Br(0), W::End, W::End]);
    }
    code.extend([
        W::LocalGet(index),
        W::I32Const(0),
        W::I32GeS,
        W::If(BlockType::Empty),
        W::LocalGet(message),
        W::StructNew(string),
        W::LocalSet(message),
        W::LocalGet(cause),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(cause),
        W::StructNew(string),
        W::LocalSet(cause),
    ]);
    code.extend(exceptions::new_throwable(
        linker.exception(Builtin::DateTimeException),
        W::RefNull(NULL_REF),
        W::LocalGet(cause),
        false,
    ));
    code.extend([W::LocalSet(cause), W::End]);
    temporal::throw_parse_error(
        linker.exception(Builtin::DateTimeParseException),
        W::LocalGet(message),
        W::LocalGet(text),
        W::LocalGet(index),
        W::LocalGet(cause),
        code,
    );
    code.push(W::End);
    new_offset(offset, linker, code)?;
    code.extend([
        W::LocalSet(offset_object),
        W::LocalGet(region),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        W::LocalGet(offset_object),
        W::Else,
        W::LocalGet(region),
        W::StructNew(string),
        W::RefNull(NULL_REF),
        W::StructNew(linker.builtin_instance(ZoneRegion.builtin())),
        W::End,
        W::LocalSet(zone),
        W::LocalGet(seconds),
        W::LocalGet(nanos),
        W::LocalGet(offset_object),
        W::LocalGet(zone),
        W::StructNew(class),
    ]);
    Ok(())
}

fn new_offset<R: Read + Seek>(
    seconds: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let factory = instant::static_call(
        0,
        ZoneOffset.builtin(),
        "ofTotalSeconds",
        OFFSET_TOTAL,
        linker,
    )?;
    code.extend([W::LocalGet(seconds), W::Call(factory)]);
    Ok(())
}

fn zone_of<R: Read + Seek>(
    offset_only: bool,
    check_argument: bool,
    linker: &mut Linker<R>,
    locals: &mut Vec<ValType>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let string = linker.runtime_string();
    let status = 1 + u32::from(check_argument);
    let (seconds, id) = (status + 1, status + 2);
    locals.extend([ValType::I32, ValType::I32, PAYLOAD]);
    require_nonnull(
        0,
        if offset_only { "offsetId" } else { "zoneId" },
        linker,
        code,
    );
    field(string, 0, 0, code);
    code.extend([
        W::RefCastNonNull(ARRAY_HEAP),
        W::I32Const(i32::from(offset_only)),
        W::Call(linker.import(Import::ZonedZone)),
        W::StructNew(string),
        W::LocalSet(id),
        W::LocalSet(seconds),
        W::LocalTee(status),
        W::If(BlockType::Empty),
        W::LocalGet(status),
        W::I32Const(2),
        W::I32Eq,
        W::If(BlockType::Empty),
    ]);
    // Registered regions are eligible only after the offset and syntax
    // checks. Preserve the original diagnostic for unknown IDs.
    if !offset_only {
        locals.push(PAYLOAD);
        provider::region(id + 1, linker, code)?;
        if check_argument {
            // Serialized region IDs may refer to a newer time-zone database.
            code.extend([
                W::LocalGet(1),
                W::I32Eqz,
                W::If(BlockType::Empty),
                W::LocalGet(0),
                W::RefNull(NULL_REF),
                W::StructNew(linker.builtin_instance(ZoneRegion.builtin())),
                W::Return,
                W::End,
            ]);
        }
    }
    for (error, branch) in [
        (RulesError.builtin(), W::Else),
        (Builtin::DateTimeException, W::End),
    ] {
        code.extend(exceptions::new_throwable(
            linker.exception(error),
            W::RefNull(NULL_REF),
            W::LocalGet(id),
            false,
        ));
        code.extend([W::Throw(TAG), branch]);
    }
    code.push(W::End);
    if !offset_only {
        code.extend([
            W::LocalGet(seconds),
            W::I32Const(abi::REGION),
            W::I32Eq,
            W::If(BlockType::Empty),
            W::LocalGet(id),
            W::RefNull(NULL_REF),
            W::StructNew(linker.builtin_instance(ZoneRegion.builtin())),
            W::Return,
            W::End,
        ]);
    }
    new_offset(seconds, linker, code)
}

fn at_instant<R: Read + Seek>(
    instance: bool,
    with_zone: bool,
    class: u32,
    linker: &mut Linker<R>,
    locals: &mut Vec<ValType>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    use crate::wasm::archive_runtime::local_date::{MAX_DAY, MIN_DAY};
    let (seconds, nanos, offset, offset_object, day) = (2, 3, 4, 5, 6);
    locals.extend([
        ValType::I64,
        ValType::I32,
        ValType::I32,
        PAYLOAD,
        ValType::I64,
    ]);
    if !instance {
        require_nonnull(0, "instant", linker, code);
    }
    require_nonnull(1, "zone", linker, code);
    if instance {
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
        ]);
        field(class, SECONDS, 0, code);
        code.push(W::LocalSet(seconds));
        field(class, NANOS, 0, code);
        code.push(W::LocalSet(nanos));
    } else {
        let instant = linker.classes.load_builtin(Builtin::Instant);
        field(instant, instant::SECONDS, 0, code);
        code.push(W::LocalSet(seconds));
        field(instant, instant::NANOS, 0, code);
        code.push(W::LocalSet(nanos));
    }
    let offset_class = linker.classes.load_builtin(ZoneOffset.builtin());
    let region_class = linker.classes.load_builtin(ZoneRegion.builtin());
    let string = linker.runtime_string();
    code.extend([
        W::LocalGet(1),
        W::RefTestNonNull(HeapType::Concrete(offset_class)),
        W::If(BlockType::Empty),
    ]);
    field(offset_class, TOTAL_SECONDS, 1, code);
    code.extend([
        W::LocalSet(offset),
        W::LocalGet(1),
        W::LocalSet(offset_object),
        W::Else,
    ]);
    // Custom IDs have no host tzdb record. Query their current rules,
    // retaining the direct host path for ordinary named regions.
    provider::is_custom(region_class, 1, linker, code)?;
    code.extend([
        W::If(BlockType::Result(PAYLOAD)),
        W::LocalGet(1),
        W::Call(virtual_call(ZoneId.builtin(), "getRules", GET_RULES, linker)?),
        W::LocalGet(seconds),
        W::LocalGet(nanos),
        W::I64ExtendI32U,
        W::Call(instant::static_call(class, Builtin::Instant, "ofEpochSecond", "(JJ)Ljava/time/Instant;", linker)?),
        W::Call(virtual_call(ZoneRules.builtin(), "getOffset", "(Ljava/time/Instant;)Ljava/time/ZoneOffset;", linker)?),
        W::LocalTee(offset_object),
    ]);
    field(offset_class, TOTAL_SECONDS, offset_object, code);
    code.extend([W::LocalSet(offset), W::Else]);
    field(region_class, ID, 1, code);
    code.extend([
        cast(string),
        W::StructGet {
            struct_type_index: string,
            field_index: 0,
        },
        W::RefCastNonNull(ARRAY_HEAP),
        W::LocalGet(seconds),
        W::Call(linker.import(Import::ZonedOffsetAt)),
        W::LocalSet(offset),
    ]);
    new_offset(offset, linker, code)?;
    code.push(W::End);
    let check_day = instant::static_call(
        0,
        Builtin::LocalDate(local_date::Class::Date),
        "ofEpochDay",
        "(J)Ljava/time/LocalDate;",
        linker,
    )?;
    code.extend([
        W::LocalSet(offset_object),
        W::End,
        W::I32Const(abi::EPOCH_DAY),
        W::LocalGet(seconds),
        W::LocalGet(nanos),
        W::LocalGet(offset),
        W::Call(linker.import(Import::ZonedField)),
        W::LocalTee(day),
        W::I64Const(MIN_DAY),
        W::I64LtS,
        W::LocalGet(day),
        W::I64Const(MAX_DAY),
        W::I64GtS,
        W::I32Or,
        W::If(BlockType::Empty),
        W::LocalGet(day),
        W::Call(check_day),
        W::Drop,
        W::End,
        W::LocalGet(seconds),
        W::LocalGet(nanos),
        W::LocalGet(offset_object),
    ]);
    if with_zone {
        code.push(W::LocalGet(1));
    } else {
        code.extend([
            W::LocalGet(seconds),
            W::LocalGet(nanos),
            W::LocalGet(offset_object),
            W::Call(instant::static_call(
                class,
                Builtin::LocalDateTime,
                "ofEpochSecond",
                "(JILjava/time/ZoneOffset;)Ljava/time/LocalDateTime;",
                linker,
            )?),
        ]);
    }
    code.push(W::StructNew(class));
    Ok(())
}

fn formatter_input<R: Read + Seek>(
    mode: W<'static>,
    zoned: u32,
    value: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    empty_chars(linker, code)?;
    code.push(mode);
    field(zoned, SECONDS, value, code);
    field(zoned, NANOS, value, code);
    offset_value(zoned, value, linker, code);
    let region = linker.classes.load_builtin(ZoneRegion.builtin());
    let string = linker.runtime_string();
    field(zoned, ZONE, value, code);
    code.extend([
        W::RefTestNonNull(HeapType::Concrete(region)),
        W::If(BlockType::Result(PAYLOAD)),
    ]);
    field(zoned, ZONE, value, code);
    code.extend([
        cast(region),
        W::StructGet {
            struct_type_index: region,
            field_index: ID,
        },
        cast(string),
        W::StructGet {
            struct_type_index: string,
            field_index: 0,
        },
        W::Else,
        W::RefNull(NULL_REF),
        W::End,
        W::RefCastNullable(ARRAY_HEAP),
    ]);
    Ok(())
}

fn format_to<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    locals: &mut Vec<ValType>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    const BUFFER: u32 = 3;
    const ERROR: u32 = 1;
    require_nonnull(1, "temporal", linker, code);
    require_nonnull(2, "appendable", linker, code);
    let builder = linker.classes.load_builtin(Builtin::StringBuilder);
    let append = virtual_call(
        Builtin::StringBuilder, "append",
        "(Ljava/lang/String;)Ljava/lang/StringBuilder;", linker,
    )?;
    exceptions::open_catch(code);
    code.extend([
        W::LocalGet(2),
        W::RefTestNonNull(HeapType::Concrete(builder)),
        W::If(BlockType::Empty),
    ]);
    formatters::render(class, Some(append), linker, locals, code)?;
    // Other Appendables receive a single StringBuilder only after success.
    code.extend([W::End, W::LocalGet(2)]);
    super::formatter::new_builder(class, BUFFER, linker, code)?;
    code.extend([
        W::LocalGet(0),
        W::LocalGet(1),
        W::Call(virtual_call(Formatter.builtin(), "format", FORMAT, linker)?),
        W::Call(append),
        W::Call(virtual_call(
            super::formatter::APPENDABLE, "append",
            "(Ljava/lang/CharSequence;)Ljava/lang/Appendable;", linker,
        )?),
        W::Drop,
        W::Return,
    ]);
    exceptions::close_catch(code);
    code.extend([
        W::LocalTee(ERROR),
        W::RefTestNonNull(HeapType::Concrete(linker.exception(Builtin::IOException))),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(ERROR),
        W::Throw(TAG),
        W::End,
        W::LocalGet(ERROR),
        W::Call(virtual_call(Builtin::Throwable, "getMessage", GET_ID, linker)?),
        W::LocalSet(BUFFER),
    ]);
    code.extend(exceptions::new_throwable(
        linker.exception(Builtin::DateTimeException),
        W::LocalGet(ERROR), W::LocalGet(BUFFER), true,
    ));
    code.push(W::Throw(TAG));
    Ok(())
}

fn format<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    locals: &mut Vec<ValType>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    require_nonnull(1, "temporal", linker, code);
    let zoned = linker.classes.load_builtin(Zoned.builtin());
    let date = linker
        .classes
        .load_builtin(Builtin::LocalDate(local_date::Class::Date));
    let style = 2;
    locals.extend([ValType::I32, PAYLOAD, ValType::I32]);
    formatters::render(class, None, linker, locals, code)?;
    field(class, STYLE, 0, code);
    code.push(W::LocalSet(style));
    code.extend([
        W::LocalGet(1),
        W::RefTestNonNull(HeapType::Concrete(zoned)),
        W::If(BlockType::Empty),
    ]);
    formatter_input(W::LocalGet(style), zoned, 1, linker, code)?;
    render_results(3, 4, linker, code);
    code.extend([
        W::Return,
        W::End,
        W::LocalGet(1),
        W::RefTestNonNull(HeapType::Concrete(date)),
        W::LocalGet(style),
        W::I32Const(abi::ISO_DATE),
        W::I32Eq,
        W::I32And,
        W::If(BlockType::Empty),
    ]);
    empty_chars(linker, code)?;
    code.push(W::LocalGet(style));
    field(date, 0, 1, code);
    code.extend([
        W::I64Const(abi::DAY_SECONDS),
        W::I64Mul,
        W::I32Const(0),
        W::I32Const(0),
        W::RefNull(ARRAY_HEAP),
    ]);
    render_results(3, 4, linker, code);
    code.extend([W::Return, W::End]);
    code.extend([
        W::LocalGet(1),
        W::RefTestNonNull(HeapType::Concrete(date)),
        W::If(BlockType::Empty),
    ]);
    throw_message(
        UnsupportedField.builtin(),
        concat::word("Unsupported field: HourOfDay", linker),
        linker,
        code,
    );
    code.extend([
        W::End,
        W::LocalGet(style),
        W::I32Const(abi::RFC_1123),
        W::I32Eq,
        W::If(BlockType::Empty),
    ]);
    throw_message(
        UnsupportedField.builtin(),
        concat::word("Unsupported field: DayOfMonth", linker),
        linker,
        code,
    );
    code.push(W::End);
    throw_message(
        UnsupportedField.builtin(),
        concat::word("Unsupported field: Year", linker),
        linker,
        code,
    );
    Ok(())
}

fn render<R: Read + Seek>(
    text: u32,
    error: u32,
    linker: &mut Linker<R>,
    locals: &mut Vec<ValType>,
    code: &mut Vec<W<'static>>,
) {
    locals.extend([PAYLOAD, ValType::I32]);
    render_results(text, error, linker, code);
}

fn render_results<R: Read + Seek>(
    text: u32,
    error: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let string = linker.runtime_string();
    code.extend([
        W::Call(linker.import(Import::ZonedFormat)),
        W::LocalSet(error),
        W::StructNew(string),
        W::LocalSet(text),
        W::LocalGet(error),
        W::If(BlockType::Empty),
    ]);
    code.extend(exceptions::new_throwable(
        linker.exception(Builtin::DateTimeException),
        W::RefNull(NULL_REF),
        W::LocalGet(text),
        false,
    ));
    code.extend([W::Throw(TAG), W::End, W::LocalGet(text)]);
}
