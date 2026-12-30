//! Zone rules and resolution of a local wall time in a zone.

use super::*;
pub(super) mod supplied;
use crate::wasm::bytecode::legacy_time_zone;
use crate::wasm::bytecode::{collections, documents::nonnull};

const RULES_CLASS: Builtin = Builtin::ZonedDateTime(ZoneRules);
const OFFSET_CLASS: Builtin = Builtin::ZonedDateTime(ZoneOffset);
const LIST: Builtin = Builtin::Collections(collections::Class::List);
const COLLECTIONS: Builtin = Builtin::Collections(collections::Class::Collections);
pub(super) const RULES_SLOT: u32 = 1;
pub(super) const RULE_ZONE: u32 = 0;
const LOCAL_DATE_TIME: &str = "Ljava/time/LocalDateTime;";
pub(super) const DATE_TIME_ZONE: &str =
    "(Ljava/time/LocalDate;Ljava/time/LocalTime;Ljava/time/ZoneId;)Ljava/time/ZonedDateTime;";
const COMPONENTS: &str = "(IIIIIIILjava/time/ZoneId;)Ljava/time/ZonedDateTime;";
pub(super) const LOCAL_OFFSET_ZONE: &str =
    "(Ljava/time/LocalDateTime;Ljava/time/ZoneOffset;Ljava/time/ZoneId;)Ljava/time/ZonedDateTime;";
const AT_LOCAL: &str = "(Ljava/time/LocalDateTime;Ljava/time/ZoneId;)Ljava/time/ZonedDateTime;";
pub(super) const OF_LOCAL: &str =
    "(Ljava/time/LocalDateTime;Ljava/time/ZoneId;Ljava/time/ZoneOffset;)Ljava/time/ZonedDateTime;";
const VALID_OFFSETS: &str = "(Ljava/time/LocalDateTime;)Ljava/util/List;";

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Rules(bool),
    FixedRules,
    Supplied,
    Equals,
    Hash,
    RuleText,
    Fixed,
    Normalize,
    DisplayName,
    SystemDefault,
    Offset(bool),
    StandardOffset,
    Daylight(bool),
    ValidOffsets,
    IsValidOffset,
    AtLocal(bool),
    Parts(bool),
    AtOffset(bool),
    AdjustLocal(bool),
    ToOffset,
    Text,
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (ZoneRegion | ZoneOffset, "getRules", GET_RULES) => Self::Rules(class == ZoneRegion),
        (ZoneRules, "of", "(Ljava/time/ZoneOffset;)Ljava/time/zone/ZoneRules;") => Self::FixedRules,
        (ZoneRules, "of", "(Ljava/time/ZoneOffset;Ljava/time/ZoneOffset;Ljava/util/List;Ljava/util/List;Ljava/util/List;)Ljava/time/zone/ZoneRules;") => Self::Supplied,
        (ZoneRules,"equals","(Ljava/lang/Object;)Z") => Self::Equals,
        (ZoneRules,"hashCode","()I") => Self::Hash,
        (ZoneRules,"toString",GET_ID) => Self::RuleText,
        (ZoneRules, "isFixedOffset", "()Z") => Self::Fixed,
        (ZoneId, "getDisplayName", DISPLAY_NAME) => Self::DisplayName,
        (ZoneId | ZoneOffset, "normalized", GET_ZONE) => Self::Normalize,
        (ZoneId, "systemDefault", GET_ZONE) => Self::SystemDefault,
        (ZoneRules, "getOffset", "(Ljava/time/Instant;)Ljava/time/ZoneOffset;" | "(Ljava/time/LocalDateTime;)Ljava/time/ZoneOffset;") =>
            Self::Offset(descriptor.contains(LOCAL_DATE_TIME)),
        (ZoneRules, "getStandardOffset", "(Ljava/time/Instant;)Ljava/time/ZoneOffset;") => Self::StandardOffset,
        (ZoneRules, "getDaylightSavings", "(Ljava/time/Instant;)Ljava/time/Duration;") => Self::Daylight(false),
        (ZoneRules, "isDaylightSavings", "(Ljava/time/Instant;)Z") => Self::Daylight(true),
        (ZoneRules, "getValidOffsets", VALID_OFFSETS) => Self::ValidOffsets,
        (ZoneRules, "isValidOffset", "(Ljava/time/LocalDateTime;Ljava/time/ZoneOffset;)Z") => Self::IsValidOffset,
        (Zoned, "of", DATE_TIME_ZONE | COMPONENTS) => Self::Parts(descriptor==COMPONENTS),
        (Zoned, "ofStrict" | "ofInstant", LOCAL_OFFSET_ZONE) => Self::AtOffset(name=="ofStrict"),
        (Zoned, "of", AT_LOCAL) => Self::AtLocal(false),
        (Zoned, "ofLocal", OF_LOCAL) => Self::AtLocal(true),
        (Zoned, "with", "(Ljava/time/temporal/TemporalAdjuster;)Ljava/time/ZonedDateTime;" |
            "(Ljava/time/temporal/TemporalAdjuster;)Ljava/time/temporal/Temporal;") =>
            Self::AdjustLocal(descriptor.ends_with("/Temporal;")),
        (Zoned, "toOffsetDateTime", "()Ljava/time/OffsetDateTime;") => Self::ToOffset,
        (OffsetDateTime, "toString", GET_ID) => Self::Text,
    }

    pub(super) fn access(self) -> u16 {
        PUBLIC
            | match self {
                Self::FixedRules
                | Self::Supplied
                | Self::AtLocal(_)
                | Self::SystemDefault
                | Self::Parts(_)
                | Self::AtOffset(_) => STATIC,
                Self::AdjustLocal(true) => BRIDGE | SYNTHETIC,
                _ => 0,
            }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        match self {
            Self::Supplied => supplied::create(class, linker, code),
            Self::Equals | Self::Hash | Self::RuleText => {
                supplied::value(self, class, linker, code)
            }
            Self::Rules(true) => {
                super::provider::uncached(class, linker, code)?;
                let rules = linker.builtin_instance(RULES_CLASS);
                field(class, RULES_SLOT, 0, code);
                code.extend([
                    W::LocalTee(1),
                    W::RefIsNull,
                    W::If(BlockType::Empty),
                ]);
                // Deserialization can retain a well-formed ID for which this
                // runtime has no rules. Validate before caching a rules object.
                field(class, ID, 0, code);
                code.extend([
                    W::Call(instant::static_call(
                        class,
                        ZoneId.builtin(),
                        "of",
                        "(Ljava/lang/String;)Ljava/time/ZoneId;",
                        linker,
                    )?),
                    W::Drop,
                    W::LocalGet(0),
                    cast(class),
                    W::LocalGet(0),
                    W::RefNull(NULL_REF),
                    W::RefNull(NULL_REF),
                    W::RefNull(NULL_REF),
                    W::RefNull(NULL_REF),
                    W::StructNew(rules),
                    W::LocalTee(1),
                    W::StructSet {
                        struct_type_index: class,
                        field_index: RULES_SLOT,
                    },
                    W::End,
                    W::LocalGet(1),
                ]);
                Ok(vec![PAYLOAD])
            }
            Self::Rules(false) | Self::FixedRules => {
                if matches!(self, Self::FixedRules) {
                    require_nonnull(0, "offset", linker, code);
                }
                code.extend([
                    W::LocalGet(0),
                    W::RefNull(NULL_REF),
                    W::RefNull(NULL_REF),
                    W::RefNull(NULL_REF),
                    W::RefNull(NULL_REF),
                    W::StructNew(linker.builtin_instance(RULES_CLASS)),
                ]);
                Ok(Vec::new())
            }
            Self::Fixed => {
                supplied::fixed(class, linker, code)?;
                field(class, RULE_ZONE, 0, code);
                zone_text(linker, code)?;
                code.push(W::Call(linker.import(Import::ZonedRulesFixed)));
                Ok(Vec::new())
            }
            Self::DisplayName => {
                require_nonnull(1, "textStyle", linker, code);
                require_nonnull(2, "locale", linker, code);
                let locale = linker
                    .classes
                    .load_builtin(Builtin::Collections(collections::Class::Locale));
                code.extend([W::LocalGet(2), cast(locale), W::LocalGet(0)]);
                zone_text(linker, code)?;
                code.push(W::I32Const(i32::from(linker.classes.target_release())));
                field(linker.classes.load_builtin(TextStyle.builtin()), 1, 1, code);
                code.extend([
                    W::Call(linker.import(Import::ZoneDisplayName)),
                    W::StructNew(linker.runtime_string()),
                ]);
                Ok(Vec::new())
            }
            Self::Normalize => {
                let epoch = linker.object_constant(Builtin::Instant, "EPOCH");
                exceptions::open_catch(code);
                code.extend([
                    W::LocalGet(0),
                    W::Call(virtual_call(
                        ZoneId.builtin(),
                        "getRules",
                        GET_RULES,
                        linker,
                    )?),
                    W::LocalTee(1),
                    W::Call(virtual_call(RULES_CLASS, "isFixedOffset", "()Z", linker)?),
                    W::If(BlockType::Result(PAYLOAD)),
                    W::LocalGet(1),
                    W::Call(linker.initialize(epoch.owner)),
                    W::GlobalGet(epoch.index),
                    W::Call(virtual_call(
                        RULES_CLASS,
                        "getOffset",
                        "(Ljava/time/Instant;)Ljava/time/ZoneOffset;",
                        linker,
                    )?),
                    W::Else,
                    W::LocalGet(0),
                    W::End,
                    W::Return,
                ]);
                exceptions::close_catch(code);
                let missing = linker.classes.load_builtin(RulesError.builtin());
                code.extend([
                    W::LocalTee(1),
                    W::RefTestNonNull(HeapType::Concrete(missing)),
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                    W::LocalGet(1),
                    W::Throw(TAG),
                    W::End,
                    W::LocalGet(0),
                ]);
                Ok(vec![PAYLOAD])
            }
            Self::SystemDefault => {
                let default = legacy_time_zone::default_zone(class, linker)?;
                let convert = virtual_call(
                    legacy_time_zone::Class::Zone.builtin(),
                    "toZoneId",
                    GET_ZONE,
                    linker,
                )?;
                code.extend([W::Call(default), W::Call(convert)]);
                Ok(Vec::new())
            }
            Self::Offset(local) => {
                supplied::begin(class, code);
                let mut extra = transitions::custom_offset(class, local, linker, code)?;
                code.push(W::End);
                let mut locals = offset_at(class, local, linker, code)?;
                locals.append(&mut extra);
                Ok(locals)
            }
            Self::StandardOffset | Self::Daylight(_) => {
                supplied::season(self, class, linker, code)?;
                if matches!(self, Self::StandardOffset) {
                    return_if_fixed(class, None, linker, code)?;
                }
                field(class, RULE_ZONE, 0, code);
                zone_text(linker, code)?;
                code.extend([
                    W::LocalGet(1),
                    W::RefIsNull,
                    W::If(BlockType::Result(ValType::I64)),
                ]);
                // Fixed rules never need to dereference the supplied instant.
                field(class, RULE_ZONE, 0, code);
                zone_text(linker, code)?;
                code.extend([
                    W::Call(linker.import(Import::ZonedRulesFixed)),
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                ]);
                nonnull(1, linker, code);
                code.extend([W::End, W::I64Const(0), W::Else]);
                let instant = linker.classes.load_builtin(Builtin::Instant);
                field(instant, instant::SECONDS, 1, code);
                code.extend([W::End, W::Call(linker.import(Import::ZonedSeasonOffsets))]);
                if let Self::Daylight(predicate) = self {
                    code.extend([W::LocalSet(2), W::Drop, W::LocalGet(2)]);
                    if predicate {
                        code.extend([W::I32Const(0), W::I32Ne]);
                    } else {
                        let seconds = instant::static_call(
                            class,
                            Builtin::Http(super::super::http::Class::Duration),
                            "ofSeconds",
                            "(J)Ljava/time/Duration;",
                            linker,
                        )?;
                        code.extend([W::I64ExtendI32S, W::Call(seconds)]);
                    }
                    Ok(vec![ValType::I32])
                } else {
                    code.extend([W::Drop, W::LocalSet(3)]);
                    new_offset(3, linker, code)?;
                    Ok(vec![PAYLOAD, ValType::I32, PAYLOAD])
                }
            }
            Self::ValidOffsets => valid_offsets(class, linker, code),
            Self::IsValidOffset => {
                let offsets = virtual_call(RULES_CLASS, "getValidOffsets", VALID_OFFSETS, linker)?;
                let contains = virtual_call(LIST, "contains", "(Ljava/lang/Object;)Z", linker)?;
                code.extend([
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::Call(offsets),
                    W::LocalGet(2),
                    W::Call(contains),
                ]);
                Ok(Vec::new())
            }
            Self::Parts(components) => {
                let (count, compose) = if components {
                    (
                        7,
                        instant::static_call(
                            class,
                            Builtin::LocalDateTime,
                            "of",
                            "(IIIIIII)Ljava/time/LocalDateTime;",
                            linker,
                        )?,
                    )
                } else {
                    (2, local_date_time::compose(linker)?)
                };
                code.extend((0..count).map(W::LocalGet));
                code.extend([
                    W::Call(compose),
                    W::LocalGet(count),
                    W::Call(instant::static_call(
                        class,
                        Zoned.builtin(),
                        "of",
                        AT_LOCAL,
                        linker,
                    )?),
                ]);
                Ok(vec![])
            }
            Self::AtOffset(strict) => at_offset(strict, class, linker, code),
            Self::AtLocal(true) => {
                linker.builtin_instance(Zoned.builtin());
                at_local(class, linker, code)
            }
            Self::AtLocal(false) => {
                let resolve =
                    instant::static_call(class, Zoned.builtin(), "ofLocal", OF_LOCAL, linker)?;
                code.extend([
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::RefNull(NULL_REF),
                    W::Call(resolve),
                ]);
                Ok(Vec::new())
            }
            Self::AdjustLocal(_) => adjust_local(class, linker, code),
            Self::ToOffset => {
                for slot in [SECONDS, NANOS, OFFSET] {
                    field(class, slot, 0, code);
                }
                code.extend([
                    W::LocalGet(0),
                    W::Call(virtual_call(
                        Zoned.builtin(),
                        "toLocalDateTime",
                        "()Ljava/time/LocalDateTime;",
                        linker,
                    )?),
                ]);
                code.push(W::StructNew(
                    linker.builtin_instance(OffsetDateTime.builtin()),
                ));
                Ok(Vec::new())
            }
            Self::Text => {
                empty_chars(linker, code)?;
                code.push(W::I32Const(abi::TO_STRING));
                field(class, SECONDS, 0, code);
                field(class, NANOS, 0, code);
                offset_value(class, 0, linker, code);
                code.push(W::RefNull(ARRAY_HEAP));
                let mut locals = Vec::new();
                render(1, 2, linker, &mut locals, code);
                Ok(locals)
            }
        }
    }
}

pub(super) fn zone_text<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let string = linker.runtime_string();
    code.extend([
        W::Call(zone_id_call(linker)?),
        cast(string),
        W::StructGet {
            struct_type_index: string,
            field_index: 0,
        },
        W::RefCastNonNull(ARRAY_HEAP),
    ]);
    Ok(())
}

pub(super) fn local_epoch<R: Read + Seek>(
    local: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let utc = linker.object_constant(OFFSET_CLASS, "UTC");
    let call = virtual_call(
        Builtin::LocalDateTime,
        "toEpochSecond",
        "(Ljava/time/ZoneOffset;)J",
        linker,
    )?;
    code.extend([
        W::LocalGet(local),
        W::Call(linker.initialize(utc.owner)),
        W::GlobalGet(utc.index),
        W::Call(call),
    ]);
    Ok(())
}

fn offset_at<R: Read + Seek>(
    class: u32,
    local: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    return_if_fixed(class, None, linker, code)?;
    code.push(W::LocalGet(2));
    zone_text(linker, code)?;
    if local {
        local_epoch(1, linker, code)?;
        code.extend([
            W::Call(linker.import(Import::ZonedLocalOffsets)),
            W::Drop,
            W::LocalSet(3),
            W::Drop,
        ]);
    } else {
        nonnull(1, linker, code);
        let instant = linker.classes.load_builtin(Builtin::Instant);
        field(instant, instant::SECONDS, 1, code);
        code.extend([
            W::Call(linker.import(Import::ZonedOffsetAt)),
            W::LocalSet(3),
        ]);
    }
    new_offset(3, linker, code)?;
    Ok(vec![PAYLOAD, ValType::I32])
}

fn return_if_fixed<R: Read + Seek>(
    class: u32,
    convert: Option<u32>,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let offset = linker.classes.load_builtin(OFFSET_CLASS);
    field(class, RULE_ZONE, 0, code);
    code.extend([
        W::LocalTee(2),
        W::RefTestNonNull(HeapType::Concrete(offset)),
        W::If(BlockType::Empty),
        W::LocalGet(2),
    ]);
    code.extend(convert.map(W::Call));
    code.extend([
        W::Return,
        W::End,
        W::LocalGet(1),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(2),
    ]);
    zone_text(linker, code)?;
    code.extend([
        W::Call(linker.import(Import::ZonedRulesFixed)),
        W::If(BlockType::Empty),
        W::LocalGet(2),
    ]);
    zone_text(linker, code)?;
    code.extend([
        W::I64Const(0),
        W::Call(linker.import(Import::ZonedOffsetAt)),
        W::LocalSet(3),
    ]);
    new_offset(3, linker, code)?;
    code.extend(convert.map(W::Call));
    code.extend([W::Return, W::End, W::End]);
    Ok(())
}

fn valid_offsets<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let legacy = linker.classes.target_release() == 8;
    let singleton = instant::static_call(
        class,
        COLLECTIONS,
        "singletonList",
        "(Ljava/lang/Object;)Ljava/util/List;",
        linker,
    )?;
    let empty = instant::static_call(
        class,
        if legacy { COLLECTIONS } else { LIST },
        if legacy { "emptyList" } else { "of" },
        "()Ljava/util/List;",
        linker,
    )?;
    supplied::valid(class, singleton, empty, linker, code)?;
    return_if_fixed(class, Some(singleton), linker, code)?;
    code.push(W::LocalGet(2));
    zone_text(linker, code)?;
    local_epoch(1, linker, code)?;
    code.extend([
        W::Call(linker.import(Import::ZonedLocalOffsets)),
        W::LocalSet(5),
        W::LocalSet(4),
        W::LocalTee(3),
        W::I32Const(abi::LOCAL_GAP),
        W::I32Eq,
        W::If(BlockType::Empty),
        W::Call(empty),
        W::Return,
        W::End,
        W::LocalGet(3),
        W::I32Const(abi::LOCAL_NORMAL),
        W::I32Eq,
        W::If(BlockType::Empty),
    ]);
    new_offset(4, linker, code)?;
    code.extend([W::Call(singleton), W::Return, W::End]);
    if legacy {
        let array_list = Builtin::Collections(collections::Class::ArrayList);
        let list = linker.builtin_instance(array_list);
        let ctor = crate::java::classfile::MethodRef {
            class: array_list.name().into(),
            name: "<init>".into(),
            descriptor: "()V".into(),
        };
        let init = linker
            .construct(class, &ctor, list, list)?
            .expect("ArrayList constructor");
        let add = virtual_call(array_list, "add", "(Ljava/lang/Object;)Z", linker)?;
        code.extend([W::StructNewDefault(list), W::LocalTee(2), W::Call(init)]);
        for local in [4, 5] {
            code.push(W::LocalGet(2));
            new_offset(local, linker, code)?;
            code.extend([W::Call(add), W::Drop]);
        }
        code.push(W::LocalGet(2));
    } else {
        new_offset(4, linker, code)?;
        new_offset(5, linker, code)?;
        code.push(W::Call(instant::static_call(
            class,
            LIST,
            "of",
            "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/List;",
            linker,
        )?));
    }
    Ok(vec![
        PAYLOAD,
        ValType::I32,
        ValType::I32,
        ValType::I32,
        PAYLOAD,
    ])
}

fn at_local<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const LOCAL: u32 = 3;
    const KIND: u32 = 4;
    const BEFORE: u32 = 5;
    const AFTER: u32 = 6;
    require_nonnull(0, "localDateTime", linker, code);
    require_nonnull(1, "zone", linker, code);
    let nano = virtual_call(Builtin::LocalDateTime, "getNano", "()I", linker)?;
    let offset_type = linker.classes.load_builtin(OFFSET_CLASS);
    local_epoch(0, linker, code)?;
    code.extend([
        W::LocalSet(LOCAL),
        W::LocalGet(1),
        W::RefTestNonNull(HeapType::Concrete(offset_type)),
        W::If(BlockType::Empty),
        W::LocalGet(LOCAL),
    ]);
    field(offset_type, TOTAL_SECONDS, 1, code);
    code.extend([
        W::I64ExtendI32S,
        W::I64Sub,
        W::LocalGet(0),
        W::Call(nano),
        W::LocalGet(1),
        W::LocalGet(1),
        W::StructNew(class),
        W::Return,
        W::End,
        W::LocalGet(1),
    ]);
    zone_text(linker, code)?;
    code.extend([
        W::LocalGet(LOCAL),
        W::Call(linker.import(Import::ZonedLocalOffsets)),
        W::LocalSet(AFTER),
        W::LocalSet(BEFORE),
        W::LocalTee(KIND),
        W::I32Const(abi::LOCAL_FOLD),
        W::I32Eq,
        W::LocalGet(2),
        W::RefIsNull,
        W::I32Eqz,
        W::I32And,
        W::If(BlockType::Empty),
    ]);
    field(offset_type, TOTAL_SECONDS, 2, code);
    code.extend([
        W::LocalGet(AFTER),
        W::I32Eq,
        W::If(BlockType::Empty),
        W::LocalGet(AFTER),
        W::LocalSet(BEFORE),
        W::End,
        W::End,
        W::LocalGet(LOCAL),
        W::LocalGet(BEFORE),
        W::I64ExtendI32S,
        W::I64Sub,
        W::LocalGet(0),
        W::Call(nano),
        W::LocalGet(AFTER),
        W::LocalGet(BEFORE),
        W::LocalGet(KIND),
        W::I32Const(abi::LOCAL_GAP),
        W::I32Eq,
        W::Select,
        W::LocalSet(AFTER),
    ]);
    code.extend([
        W::LocalGet(KIND),
        W::I32Const(abi::LOCAL_FOLD),
        W::I32Eq,
        W::LocalGet(2),
        W::RefIsNull,
        W::I32Eqz,
        W::I32And,
        W::If(BlockType::Result(PAYLOAD)),
    ]);
    field(offset_type, TOTAL_SECONDS, 2, code);
    code.extend([
        W::LocalGet(AFTER),
        W::I32Eq,
        W::If(BlockType::Result(PAYLOAD)),
        W::LocalGet(2),
        W::Else,
    ]);
    new_offset(AFTER, linker, code)?;
    code.extend([W::End, W::Else]);
    new_offset(AFTER, linker, code)?;
    code.push(W::End);
    code.extend([W::LocalGet(1), W::StructNew(class)]);
    Ok(vec![ValType::I64, ValType::I32, ValType::I32, ValType::I32])
}

fn adjust_local<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let zoned = Zoned.builtin();
    let offset_date = OffsetDateTime.builtin();
    let date = Builtin::LocalDate(local_date::Class::Date);
    let resolve = instant::static_call(class, zoned, "ofLocal", OF_LOCAL, linker)?;
    let to_local = virtual_call(
        zoned,
        "toLocalDateTime",
        "()Ljava/time/LocalDateTime;",
        linker,
    )?;
    for part in [
        date,
        Builtin::LocalTime,
        Builtin::LocalDateTime,
        offset_date,
    ] {
        let part_class = linker.classes.load_builtin(part);
        code.extend([
            W::LocalGet(1),
            W::RefTestNonNull(HeapType::Concrete(part_class)),
            W::If(BlockType::Empty),
        ]);
        if part == date || part == Builtin::LocalTime {
            let (name, descriptor) = if part == date {
                code.push(W::LocalGet(1));
                ("toLocalTime", "()Ljava/time/LocalTime;")
            } else {
                ("toLocalDate", "()Ljava/time/LocalDate;")
            };
            let other = virtual_call(zoned, name, descriptor, linker)?;
            code.extend([W::LocalGet(0), W::Call(other)]);
            if part == Builtin::LocalTime {
                code.push(W::LocalGet(1));
            }
            code.push(W::Call(local_date_time::compose(linker)?));
        } else {
            code.push(W::LocalGet(1));
            if part == offset_date {
                let local = virtual_call(
                    part,
                    "toLocalDateTime",
                    "()Ljava/time/LocalDateTime;",
                    linker,
                )?;
                code.push(W::Call(local));
            }
        }
        field(class, ZONE, 0, code);
        if part == offset_date {
            let offset = virtual_call(part, "getOffset", GET_OFFSET, linker)?;
            code.extend([W::LocalGet(1), W::Call(offset)]);
        } else {
            field(class, OFFSET, 0, code);
        }
        code.extend([W::Call(resolve), W::Return, W::End]);
    }
    let instant_class = linker.classes.load_builtin(Builtin::Instant);
    let at_instant = instant::static_call(class, zoned, "ofInstant", AT_INSTANT, linker)?;
    code.extend([
        W::LocalGet(1),
        W::RefTestNonNull(HeapType::Concrete(instant_class)),
        W::If(BlockType::Empty),
        W::LocalGet(1),
    ]);
    field(class, ZONE, 0, code);
    code.extend([W::Call(at_instant), W::Return, W::End]);

    let offset_type = linker.classes.load_builtin(OFFSET_CLASS);
    let get_rules = virtual_call(ZoneId.builtin(), "getRules", GET_RULES, linker)?;
    let valid = virtual_call(
        RULES_CLASS,
        "isValidOffset",
        "(Ljava/time/LocalDateTime;Ljava/time/ZoneOffset;)Z",
        linker,
    )?;
    code.extend([
        W::LocalGet(1),
        W::RefTestNonNull(HeapType::Concrete(offset_type)),
        W::If(BlockType::Empty),
    ]);
    field(class, OFFSET, 0, code);
    let equals = virtual_call(OFFSET_CLASS, "equals", "(Ljava/lang/Object;)Z", linker)?;
    code.extend([
        W::LocalGet(1),
        W::Call(equals),
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::Return,
        W::End,
    ]);
    field(class, ZONE, 0, code);
    code.extend([
        W::Call(get_rules),
        W::LocalGet(0),
        W::Call(to_local),
        W::LocalTee(2),
        W::LocalGet(1),
        W::Call(valid),
        W::If(BlockType::Empty),
        W::LocalGet(2),
    ]);
    field(class, ZONE, 0, code);
    code.extend([
        W::LocalGet(1),
        W::Call(resolve),
        W::Return,
        W::End,
        W::LocalGet(0),
        W::Return,
        W::End,
    ]);

    let adjust = virtual_call(
        Builtin::Temporal(temporal::Class::Adjuster),
        "adjustInto",
        "(Ljava/time/temporal/Temporal;)Ljava/time/temporal/Temporal;",
        linker,
    )?;
    code.extend([W::LocalGet(1), W::LocalGet(0), W::Call(adjust)]);
    linker.checked_cast(class, 2, code);
    Ok(vec![PAYLOAD])
}

// A valid explicit offset disambiguates the two sides of a fold. Unlike
// ofLocal, ofInstant keeps the instant even when the offset is invalid.
fn at_offset<R: Read + Seek>(
    strict: bool,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    for (i, label) in ["localDateTime", "offset", "zone"].into_iter().enumerate() {
        require_nonnull(i as u32, label, linker, code);
    }
    code.extend([
        W::LocalGet(2),
        W::Call(virtual_call(
            ZoneId.builtin(),
            "getRules",
            GET_RULES,
            linker,
        )?),
        W::LocalGet(0),
        W::Call(virtual_call(
            RULES_CLASS,
            "getValidOffsets",
            VALID_OFFSETS,
            linker,
        )?),
        W::LocalTee(3),
        W::LocalGet(1),
        W::Call(virtual_call(
            LIST,
            "contains",
            "(Ljava/lang/Object;)Z",
            linker,
        )?),
        W::If(BlockType::Empty),
    ]);
    let epoch = virtual_call(
        Builtin::LocalDateTime,
        "toEpochSecond",
        "(Ljava/time/ZoneOffset;)J",
        linker,
    )?;
    let nano = virtual_call(Builtin::LocalDateTime, "getNano", "()I", linker)?;
    code.extend([
        W::LocalGet(0),
        W::LocalGet(1),
        W::Call(epoch),
        W::LocalGet(0),
        W::Call(nano),
        W::LocalGet(1),
        W::LocalGet(2),
        W::StructNew(class),
        W::Return,
        W::End,
    ]);
    if strict {
        code.extend([
            W::LocalGet(3),
            W::Call(virtual_call(LIST, "isEmpty", "()Z", linker)?),
            W::If(BlockType::Result(PAYLOAD)),
        ]);
        code.push(W::Call(concat::word("LocalDateTime '", linker)));
        concat::object_string(0, linker, code)?;
        code.push(W::Call(concat::word("' does not exist in zone '", linker)));
        concat::object_string(2, linker, code)?;
        code.extend([
            W::Call(concat::word(
                "' due to a gap in the local time-line, typically caused by daylight savings",
                linker,
            )),
            W::Call(linker.concatenate_strings(5)),
            W::Else,
        ]);
        code.push(W::Call(concat::word("ZoneOffset '", linker)));
        concat::object_string(1, linker, code)?;
        code.push(W::Call(concat::word(
            "' is not valid for LocalDateTime '",
            linker,
        )));
        concat::object_string(0, linker, code)?;
        code.push(W::Call(concat::word("' in zone '", linker)));
        concat::object_string(2, linker, code)?;
        code.extend([
            W::Call(concat::word("'", linker)),
            W::Call(linker.concatenate_strings(7)),
            W::End,
            W::LocalSet(3),
        ]);
        exceptions::throw_new_with_message(
            linker.exception(Builtin::DateTimeException),
            W::LocalGet(3),
            code,
        );
    } else {
        code.extend([
            W::LocalGet(0),
            W::LocalGet(1),
            W::Call(epoch),
            W::LocalGet(0),
            W::Call(nano),
            W::I64ExtendI32S,
            W::Call(instant::static_call(
                class,
                Builtin::Instant,
                "ofEpochSecond",
                "(JJ)Ljava/time/Instant;",
                linker,
            )?),
            W::LocalGet(2),
            W::Call(instant::static_call(
                class,
                Zoned.builtin(),
                "ofInstant",
                AT_INSTANT,
                linker,
            )?),
        ]);
    }
    Ok(vec![PAYLOAD])
}
