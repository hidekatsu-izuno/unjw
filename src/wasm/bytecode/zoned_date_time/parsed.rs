//! Formatter parse results and temporal queries.

use super::*;
use crate::wasm::archive_runtime::chrono::Field;
use wasm_encoder::RefType;

mod custom_fields;
pub(super) use custom_fields::close_parse_catch;
mod queries;
mod text;
mod zoned;
pub(in crate::wasm::bytecode) use queries::{chrono_local_query, default_query};

const ACCESSOR: Builtin = Builtin::Temporal(temporal::Class::Accessor);
const TEMPORAL_FIELD: Builtin = Builtin::Temporal(temporal::Class::Field);
const TEMPORAL_QUERY: Builtin = Builtin::Temporal(temporal::Class::Query);
const LONG: &str = "(Ljava/time/temporal/TemporalField;)J";
const SUPPORTS: &str = "(Ljava/time/temporal/TemporalField;)Z";
const RANGE: &str = "(Ljava/time/temporal/TemporalField;)Ljava/time/temporal/ValueRange;";
const QUERY: &str = "(Ljava/time/temporal/TemporalQuery;)Ljava/lang/Object;";
const QUERY_FROM: &str = "(Ljava/time/temporal/TemporalAccessor;)Ljava/lang/Object;";
const FACTORY: &str = "()Ljava/time/temporal/TemporalQuery;";
const EXTERN: ValType = ValType::Ref(RefType::EXTERNREF);
const ZONE_ID: u32 = 1;
pub(in crate::wasm::bytecode) const CALENDAR: u32 = 3;
pub(in crate::wasm::bytecode) const PROVIDER_DATE: u32 = 4;
pub(super) const FIELDS: &[ValType] = &[EXTERN, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD];

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Access {
    Supports,
    Int,
    Long,
    Range,
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Text,
    Parse(bool),
    Access(Class, Access),
    SupportsUnit(Class),
    ZonedFrom,
    Query(Class),
    Factory(queries::Kind),
    QueryFrom,
    ZoneFrom(Class),
    OffsetFrom,
    TimeFrom,
    OffsetParse(Class, bool),
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (Formatter, "parse", "(Ljava/lang/CharSequence;)Ljava/time/temporal/TemporalAccessor;") =>
            Self::Parse(false),
        (Formatter, "parse", "(Ljava/lang/CharSequence;Ljava/time/temporal/TemporalQuery;)Ljava/lang/Object;") =>
            Self::Parse(true),
        (Parsed, "toString", GET_ID) => Self::Text,
        (Parsed | Zoned | OffsetDateTime | OffsetTime | ZoneOffset, "isSupported", SUPPORTS) => Self::Access(class,Access::Supports),
        (Parsed | Zoned | OffsetDateTime | OffsetTime | ZoneOffset | Chrono, "get", "(Ljava/time/temporal/TemporalField;)I") => Self::Access(class,Access::Int),
        (Parsed | Zoned | OffsetDateTime | OffsetTime | ZoneOffset | Chrono, "getLong", LONG) => Self::Access(class,Access::Long),
        (Parsed | Zoned | OffsetDateTime | OffsetTime | ZoneOffset | Chrono, "range", RANGE) => Self::Access(class,Access::Range),
        (Parsed | Zoned | OffsetDateTime | OffsetTime | ZoneOffset | Chrono, "query", QUERY) => Self::Query(class),
        (Chrono | Zoned | OffsetDateTime | OffsetTime,"isSupported","(Ljava/time/temporal/TemporalUnit;)Z") => Self::SupportsUnit(class),
        (Zoned,"from","(Ljava/time/temporal/TemporalAccessor;)Ljava/time/ZonedDateTime;") => Self::ZonedFrom,
        (Formatter, "parsedLeapSecond", FACTORY) => Self::Factory(queries::Kind::LeapSecond),
        (Formatter, "parsedExcessDays", FACTORY) => Self::Factory(queries::Kind::ExcessDays),
        (Queries, "chronology", FACTORY) => Self::Factory(queries::Kind::Chronology),
        (Queries, "precision", FACTORY) => Self::Factory(queries::Kind::Precision),
        (Queries, "zoneId", FACTORY) => Self::Factory(queries::Kind::ZoneId),
        (Queries, "zone", FACTORY) => Self::Factory(queries::Kind::Zone),
        (Queries, "offset", FACTORY) => Self::Factory(queries::Kind::Offset),
        (Queries, "localDate", FACTORY) => Self::Factory(queries::Kind::LocalDate),
        (Queries, "localTime", FACTORY) => Self::Factory(queries::Kind::LocalTime),
        (QueryValue, "queryFrom", QUERY_FROM) => Self::QueryFrom,
        (ZoneId, "from", "(Ljava/time/temporal/TemporalAccessor;)Ljava/time/ZoneId;") => Self::ZoneFrom(class),
        (ZoneOffset, "from", "(Ljava/time/temporal/TemporalAccessor;)Ljava/time/ZoneOffset;") => Self::ZoneFrom(class),
        (OffsetTime, "from", "(Ljava/time/temporal/TemporalAccessor;)Ljava/time/OffsetTime;") => Self::TimeFrom,
        (OffsetDateTime, "parse", "(Ljava/lang/CharSequence;)Ljava/time/OffsetDateTime;") => Self::OffsetParse(class,false),
        (OffsetDateTime, "parse", "(Ljava/lang/CharSequence;Ljava/time/format/DateTimeFormatter;)Ljava/time/OffsetDateTime;") => Self::OffsetParse(class,true),
        (OffsetTime, "parse", "(Ljava/lang/CharSequence;)Ljava/time/OffsetTime;") => Self::OffsetParse(class,false),
        (OffsetTime, "parse", "(Ljava/lang/CharSequence;Ljava/time/format/DateTimeFormatter;)Ljava/time/OffsetTime;") => Self::OffsetParse(class,true),
        (OffsetDateTime, "from", "(Ljava/time/temporal/TemporalAccessor;)Ljava/time/OffsetDateTime;") => Self::OffsetFrom,
    }

    pub(super) fn access(self) -> u16 {
        PUBLIC
            | if matches!(
                self,
                Self::Factory(_)
                    | Self::ZonedFrom
                    | Self::ZoneFrom(_)
                    | Self::OffsetFrom
                    | Self::TimeFrom
                    | Self::OffsetParse(..)
            ) {
                STATIC
            } else {
                0
            }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        match self {
            Self::Text => text::emit(class, linker, code),
            Self::Parse(query) => parse(query, class, linker, code),
            Self::Access(owner, access) => get(owner, access, class, linker, code),
            Self::SupportsUnit(owner) => zoned::supports_unit(owner, linker, code),
            Self::ZonedFrom => zoned::from(class, linker, code),
            Self::Query(owner) => {
                require_nonnull(1, "query", linker, code);
                if owner == Chrono {
                    queries::chrono_zoned(linker, code)?;
                } else {
                    default_query(linker, code)?;
                }
                Ok(Vec::new())
            }
            Self::Factory(kind) => {
                queries::factory(kind, linker, code);
                Ok(Vec::new())
            }
            Self::QueryFrom => queries::from(class, linker, code),
            Self::ZoneFrom(owner) => {
                local_time::from_temporal(owner.builtin(), linker, code)?;
                Ok(vec![PAYLOAD])
            }
            Self::OffsetFrom => queries::offset_date_time(class, linker, code),
            Self::TimeFrom => queries::offset_time(class, linker, code),
            Self::OffsetParse(kind, explicit) => {
                if explicit {
                    return parse_formatted(kind.builtin(), class, linker, code);
                } else {
                    let name = if kind == OffsetTime {
                        "ISO_OFFSET_TIME"
                    } else {
                        "ISO_OFFSET_DATE_TIME"
                    };
                    let format = linker.object_constant(Formatter.builtin(), name);
                    code.extend([
                        W::Call(linker.initialize(format.owner)),
                        W::GlobalGet(format.index),
                    ]);
                }
                let descriptor = if kind == OffsetTime {
                    "(Ljava/time/temporal/TemporalAccessor;)Ljava/time/OffsetTime;"
                } else {
                    "(Ljava/time/temporal/TemporalAccessor;)Ljava/time/OffsetDateTime;"
                };
                code.extend([
                    W::LocalGet(0),
                    W::Call(virtual_call(
                        Formatter.builtin(),
                        "parse",
                        "(Ljava/lang/CharSequence;)Ljava/time/temporal/TemporalAccessor;",
                        linker,
                    )?),
                    W::Call(instant::static_call(
                        class,
                        kind.builtin(),
                        "from",
                        descriptor,
                        linker,
                    )?),
                ]);
                Ok(Vec::new())
            }
        }
    }
}

fn parse<R: Read + Seek>(
    query: bool,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let text = 2 + u32::from(query);
    let (handle, zone, index, message, cause) = (text + 1, text + 2, text + 3, text + 4, text + 5);
    let string = linker.runtime_string();
    require_nonnull(1, "text", linker, code);
    if query {
        require_nonnull(2, "query", linker, code);
    }
    temporal::string_from_sequence(1, linker, code)?;
    code.push(W::LocalSet(text));
    let calendar = custom_fields::calendar_slot(text);
    formatters::calendar_mask(class, 0, true, linker, code);
    code.push(W::LocalSet(calendar));
    field(string, 0, text, code);
    code.push(W::RefCastNonNull(ARRAY_HEAP));
    formatters::parse_input(0, Some(calendar), linker, code)?;
    let store_result = [
        W::LocalSet(cause),
        W::LocalSet(message),
        W::LocalSet(index),
        W::LocalSet(zone),
        W::LocalSet(handle),
    ];
    code.extend([
        W::I32Const(i32::from(linker.classes.target_release())),
        W::Call(linker.import(Import::ZonedTemporalParse)),
    ]);
    code.extend(store_result.clone());
    // Reuse the custom-field value local while parsing the input.
    let day = text + 8;
    code.extend([
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(index),
        W::I32Const(abi::pattern::REQUEST_LABELS),
        W::I32Ne,
        W::LocalGet(index),
        W::I32Const(abi::pattern::REQUEST_DATE),
        W::I32GtS,
        W::I32And,
        W::BrIf(1),
        W::Block(BlockType::Empty),
    ]);
    exceptions::open_catch(code);
    code.extend([
        W::LocalGet(index),
        W::I32Const(abi::pattern::REQUEST_LABELS),
        W::I32Eq,
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::LocalSet(index),
    ]);
    formatters::provider_labels(class, index, message, true, linker, code)?;
    code.extend([
        W::Else,
        W::I32Const(abi::pattern::REQUEST_DATE),
        W::LocalGet(index),
        W::I32Sub,
        W::LocalSet(index),
    ]);
    fields::base_day(class, 0, index, linker, code)?;
    code.extend([W::LocalSet(day), W::End]);
    code.push(W::Br(2));
    custom_fields::close_parse_catch(text, cause, message, linker, code)?;
    code.push(W::End);
    field(string, 0, text, code);
    code.push(W::RefCastNonNull(ARRAY_HEAP));
    field(class, formatters::PROGRAM, 0, code);
    code.extend([
        W::RefAsNonNull,
        W::LocalGet(handle),
        W::RefAsNonNull,
        W::LocalGet(index),
        W::LocalGet(day),
        W::Call(linker.import(Import::ZonedResumeParse)),
    ]);
    code.extend(store_result);
    code.extend([
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(handle),
        W::RefIsNull,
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
        W::LocalGet(index),
        W::I32Const(abi::pattern::ARITHMETIC_ERROR),
        W::I32Eq,
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::LocalSet(index),
    ]);
    code.extend(exceptions::new_throwable(
        linker.exception(Builtin::ArithmeticException),
        W::RefNull(NULL_REF),
        W::LocalGet(cause),
        false,
    ));
    code.extend([W::LocalSet(cause), W::Else]);
    code.extend(exceptions::new_throwable(
        linker.exception(Builtin::DateTimeException),
        W::RefNull(NULL_REF),
        W::LocalGet(cause),
        false,
    ));
    code.extend([W::LocalSet(cause), W::End, W::End]);
    temporal::throw_parse_error(
        linker.exception(Builtin::DateTimeParseException),
        W::LocalGet(message),
        W::LocalGet(text),
        W::LocalGet(index),
        W::LocalGet(cause),
        code,
    );
    code.push(W::End);
    let parsed = linker.builtin_instance(Parsed.builtin());
    let zone_of = instant::static_call(
        class,
        ZoneId.builtin(),
        "of",
        "(Ljava/lang/String;)Ljava/time/ZoneId;",
        linker,
    )?;
    code.extend([
        W::LocalGet(handle),
        W::LocalGet(zone),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        W::RefNull(NULL_REF),
        W::Else,
        W::LocalGet(zone),
        W::StructNew(string),
        W::Call(zone_of),
        W::End,
    ]);
    code.push(W::RefNull(NULL_REF));
    // Keep the parse status in index until resolve reads PROVIDER_WEEKS.
    // Its week flag local is free until that point.
    parsed_calendar(handle, custom_fields::week_slot(text), Some(class), linker, code);
    code.extend([W::RefNull(NULL_REF), W::StructNew(parsed)]);
    let extra = custom_fields::resolve(class, parsed, text, linker, code)?;
    if query {
        let query_from = virtual_call(TEMPORAL_QUERY, "queryFrom", QUERY_FROM, linker)?;
        // Conversion by a TemporalQuery is part of parsing. Wrap runtime
        // failures with the input text and retain the original cause.
        code.extend([W::LocalSet(message), W::Block(BlockType::Result(PAYLOAD))]);
        exceptions::open_catch(code);
        code.extend([W::LocalGet(2), W::LocalGet(message), W::Call(query_from), W::Br(2)]);
        custom_fields::close_parse_catch(text, cause, message, linker, code)?;
        code.push(W::End);
    }
    let mut locals = vec![PAYLOAD, EXTERN, PAYLOAD, ValType::I32, PAYLOAD, PAYLOAD];
    locals.extend(extra);
    Ok(locals)
}

// Text takes precedence over the formatter's override. parseUnresolved
// only exposes chronology information that was actually parsed.
pub(super) fn parsed_calendar<R: Read + Seek>(
    handle: u32,
    scratch: u32,
    formatter: Option<u32>,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    use abi::pattern;
    code.extend([
        W::LocalGet(handle),
        W::RefAsNonNull,
        W::I32Const(2),
        W::Call(linker.import(Import::ZonedParsedInfo)),
        W::LocalSet(scratch),
        W::Block(BlockType::Result(PAYLOAD)),
    ]);
    for (mask, owner) in [
        (0, IsoChronology.builtin()),
        (pattern::HIJRAH, local_date::Class::HijrahChronology.builtin()),
        (pattern::JAPANESE, local_date::Class::JapaneseChronology.builtin()),
        (pattern::MINGUO, local_date::Class::MinguoChronology.builtin()),
        (pattern::THAI, local_date::Class::ThaiBuddhistChronology.builtin()),
    ] {
        let slot = linker.object_constant(owner, "INSTANCE");
        code.extend([
            W::LocalGet(scratch),
            W::I32Const(mask),
            W::I32Eq,
            W::If(BlockType::Empty),
            W::Call(linker.initialize(slot.owner)),
            W::GlobalGet(slot.index),
            W::Br(1),
            W::End,
        ]);
    }
    if let Some(class) = formatter {
        field(class, formatters::CHRONOLOGY, 0, code);
        code.extend([W::RefIsNull, W::If(BlockType::Result(PAYLOAD))]);
        iso(linker, code);
        code.push(W::Else);
        field(class, formatters::CHRONOLOGY, 0, code);
        code.push(W::End);
    } else {
        code.push(W::RefNull(NULL_REF));
    }
    code.push(W::End);
}

fn get<R: Read + Seek>(
    owner: Class,
    access: Access,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let chrono = linker.classes.load_builtin(Builtin::ChronoField);
    if matches!(access, Access::Supports) {
        code.extend([
            W::LocalGet(1),
            W::RefIsNull,
            W::If(BlockType::Empty),
            W::I32Const(0),
            W::Return,
            W::End,
        ]);
    } else {
        super::super::documents::nonnull(1, linker, code);
    }
    if owner == OffsetTime && matches!(access, Access::Int) {
        temporal::get_int(linker, code, 2)?;
        return Ok(vec![PAYLOAD]);
    }
    let (method, descriptor) = match access {
        Access::Supports => ("isSupportedBy", "(Ljava/time/temporal/TemporalAccessor;)Z"),
        Access::Range => (
            "rangeRefinedBy",
            "(Ljava/time/temporal/TemporalAccessor;)Ljava/time/temporal/ValueRange;",
        ),
        Access::Int | Access::Long => ("getFrom", "(Ljava/time/temporal/TemporalAccessor;)J"),
    };
    let fallback = virtual_call(TEMPORAL_FIELD, method, descriptor, linker)?;
    code.extend([
        W::LocalGet(1),
        W::RefTestNonNull(HeapType::Concrete(chrono)),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    if owner == Parsed && matches!(access, Access::Long | Access::Supports) {
        custom_fields::read(class, matches!(access, Access::Supports), linker, code)?;
    }
    if owner == Parsed && !matches!(access, Access::Int) {
        // A parsed Q can exist without a month. Otherwise let IsoFields
        // derive the quarter from the resolved date as usual.
        let iso = linker.classes.load_builtin(Builtin::IsoField);
        code.extend([
            W::LocalGet(1),
            W::RefTestNonNull(HeapType::Concrete(iso)),
            W::If(BlockType::Empty),
        ]);
        field(iso, 1, 1, code);
        code.extend([W::I32Const(1), W::I32GeS, W::If(BlockType::Empty)]);
        if matches!(access, Access::Long) {
            code.push(W::Block(BlockType::Result(ValType::I64)));
        }
        field(class, 0, 0, code);
        code.push(W::RefAsNonNull);
        // IsoFields ordinals 1..=3 map to the three negative field keys.
        code.push(W::I32Const(0));
        field(iso, 1, 1, code);
        code.extend([
            W::I32Sub,
            W::I32Const(i32::from(linker.classes.target_release())),
            W::Call(linker.import(Import::ZonedTemporalFieldValue)),
        ]);
        if matches!(access, Access::Long) {
            code.extend([W::BrIf(0), W::Drop, W::Br(1), W::End, W::Return]);
        } else {
            code.push(W::If(BlockType::Empty));
            if matches!(access, Access::Range) {
                let range = virtual_call(TEMPORAL_FIELD, "range", "()Ljava/time/temporal/ValueRange;", linker)?;
                code.extend([W::LocalGet(1), W::Call(range)]);
            } else {
                code.push(W::I32Const(1));
            }
            code.extend([W::Return, W::End, W::Drop]);
        }
        code.extend([W::End, W::End]);
    }
    if owner == Parsed && matches!(access, Access::Long | Access::Supports) {
        crate::wasm::bytecode::chrono::week_field::read_parsed(
            class,
            matches!(access, Access::Supports),
            linker,
            code,
        )?;
    }
    if matches!(access, Access::Int) {
        temporal::get_int(linker, code, if owner == Parsed { 3 } else { 2 })?;
    } else {
        code.extend([W::LocalGet(1), W::LocalGet(0), W::Call(fallback)]);
    }
    code.extend([W::Return, W::End]);
    if owner != Parsed {
        return zoned::access(owner, access, class, linker, code);
    }
    // A provider can expose a non-ISO year, month or era for the same epoch day.
    if !matches!(access, Access::Range) {
        field(class, PROVIDER_DATE, 0, code);
        code.extend([
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::LocalGet(1),
            W::Call(virtual_call(
                Builtin::ChronoField,
                "isDateBased",
                "()Z",
                linker,
            )?),
            W::If(BlockType::Empty),
        ]);
        field(class, PROVIDER_DATE, 0, code);
        let (name, desc) = match access {
            Access::Supports => ("isSupported", SUPPORTS),
            Access::Int => ("get", "(Ljava/time/temporal/TemporalField;)I"),
            _ => ("getLong", LONG),
        };
        code.extend([
            W::LocalGet(1),
            W::Call(virtual_call(ACCESSOR, name, desc, linker)?),
            W::Return,
            W::End,
            W::End,
        ]);
    }
    field(class, 0, 0, code);
    code.push(W::RefAsNonNull);
    field(chrono, 1, 1, code);
    code.extend([
        W::I32Const(i32::from(linker.classes.target_release())),
        W::Call(linker.import(Import::ZonedTemporalFieldValue)),
    ]);
    if matches!(access, Access::Supports) {
        code.extend([W::LocalSet(2), W::Drop, W::LocalGet(2)]);
        return Ok(vec![ValType::I32]);
    }
    code.extend([W::I32Eqz, W::If(BlockType::Empty)]);
    let show = virtual_call(Builtin::ChronoField, "toString", GET_ID, linker)?;
    code.extend([
        W::Call(concat::word("Unsupported field: ", linker)),
        W::LocalGet(1),
        W::Call(show),
        W::Call(linker.concatenate_strings(2)),
        W::LocalSet(3),
    ]);
    exceptions::throw_new_with_message(
        linker.exception(UnsupportedField.builtin()),
        W::LocalGet(3),
        code,
    );
    code.extend([W::End, W::LocalSet(2)]);
    match access {
        Access::Int => {
            let check = virtual_call(Builtin::ChronoField, "checkValidIntValue", "(J)I", linker)?;
            code.extend([W::LocalGet(1), W::LocalGet(2), W::Call(check)]);
        }
        Access::Long => code.push(W::LocalGet(2)),
        Access::Range => {
            let range = virtual_call(
                Builtin::ChronoField,
                "range",
                "()Ljava/time/temporal/ValueRange;",
                linker,
            )?;
            code.extend([W::LocalGet(1), W::Call(range)]);
        }
        Access::Supports => unreachable!(),
    }
    Ok(vec![ValType::I64, PAYLOAD])
}

fn chrono_field<R: Read + Seek>(field: Field, linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    let chrono = linker.classes.load_builtin(Builtin::ChronoField);
    code.extend([
        W::Call(linker.initialize(chrono)),
        W::GlobalGet(
            linker
                .object_constant(Builtin::ChronoField, field.name())
                .index,
        ),
    ]);
}

pub(in crate::wasm::bytecode) fn instant_from<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    require_nonnull(0, "temporal", linker, code);
    code.extend([
        W::LocalGet(0),
        W::RefTestNonNull(HeapType::Concrete(class)),
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::Return,
        W::End,
    ]);
    for source in [Zoned.builtin(), OffsetDateTime.builtin()] {
        let source_type = linker.classes.load_builtin(source);
        let to_instant = virtual_call(source, "toInstant", TO_INSTANT, linker)?;
        code.extend([
            W::LocalGet(0),
            W::RefTestNonNull(HeapType::Concrete(source_type)),
            W::If(BlockType::Empty),
            W::LocalGet(0),
            W::Call(to_instant),
            W::Return,
            W::End,
        ]);
    }
    let get_long = virtual_call(ACCESSOR, "getLong", LONG, linker)?;
    let get = virtual_call(
        ACCESSOR,
        "get",
        "(Ljava/time/temporal/TemporalField;)I",
        linker,
    )?;
    let factory = instant::static_call(
        class,
        Builtin::Instant,
        "ofEpochSecond",
        "(JJ)Ljava/time/Instant;",
        linker,
    )?;
    exceptions::open_catch(code);
    code.push(W::LocalGet(0));
    chrono_field(Field::InstantSeconds, linker, code);
    code.extend([W::Call(get_long), W::LocalGet(0)]);
    chrono_field(Field::NanoOfSecond, linker, code);
    code.extend([W::Call(get), W::I64ExtendI32S, W::Call(factory), W::Return]);
    local_time::close_from_catch(Builtin::Instant, linker, code)
}
