//! Pattern formatter values and formatting of Java temporal objects.

use super::*;
use crate::wasm::archive_runtime::zoned_date_time::pattern;
use wasm_encoder::{AbstractHeapType, RefType};

pub(super) const RESOLVER_FIELDS: u32 = 8;
pub(super) const PROGRAM: u32 = 1;
const LOCALE: u32 = 2;
pub(super) const DECIMAL: u32 = 7;
pub(super) const RESOLVER: u32 = 5;
pub(super) const CHRONOLOGY: u32 = 4;
const ZONE_OVERRIDE: u32 = 3;
const EXTERN_HEAP: HeapType = HeapType::Abstract {
    shared: false,
    ty: AbstractHeapType::Extern,
};
const EXTERN: ValType = ValType::Ref(RefType::EXTERNREF);
pub(super) const FIELDS: &[ValType] = &[
    ValType::I32,
    EXTERN,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
];

pub(super) fn constant<R: Read + Seek>(
    value: i32,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.push(W::I32Const(value));
    if value == abi::ISO_INSTANT {
        code.extend([
            W::I32Const(!value),
            W::Call(linker.format_locale()),
            W::RefCastNonNull(HeapType::Abstract {
                shared: false,
                ty: AbstractHeapType::Struct,
            }),
            W::I32Const(i32::from(linker.classes.target_release())),
            W::Call(linker.import(Import::ZonedPatternPreset)),
        ]);
    } else {
        code.push(W::RefNull(EXTERN_HEAP));
    }
    code.extend([W::RefNull(NULL_REF), W::RefNull(NULL_REF)]);
    if matches!(
        value,
        abi::ISO_TIME | abi::ISO_OFFSET_TIME | abi::ISO_OPTIONAL_TIME | abi::ISO_INSTANT
    ) {
        code.push(W::RefNull(NULL_REF));
    } else {
        iso(linker, code);
    }
    push_resolver(
        if value == abi::RFC_1123 {
            "SMART"
        } else {
            "STRICT"
        },
        linker,
        code,
    );
    code.push(W::RefNull(NULL_REF));
    decimal::standard(linker, code);
    code.push(W::RefNull(NULL_REF));
    code.push(W::StructNew(class));
}

pub(super) fn push_resolver<R: Read + Seek>(
    name: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let style = linker.object_constant(ResolverStyle.builtin(), name);
    code.extend([
        W::Call(linker.initialize(style.owner)),
        W::GlobalGet(style.index),
    ]);
}

pub(super) fn resolver<R: Read + Seek>(
    set: bool,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    if set {
        require_nonnull(1, "resolverStyle", linker, code);
    }
    field(class, RESOLVER, 0, code);
    if set {
        code.extend([
            W::LocalGet(1),
            W::RefEq,
            W::If(BlockType::Empty),
            W::LocalGet(0),
            W::Return,
            W::End,
        ]);
        for slot in 0..RESOLVER {
            field(class, slot, 0, code);
        }
        code.push(W::LocalGet(1));
        field(class, fields::FORMAT_FIELDS, 0, code);
        field(class, DECIMAL, 0, code);
        field(class, RESOLVER_FIELDS, 0, code);
        code.push(W::StructNew(class));
    }
}

/// Keep the normal Java signature and checks even when a constant reaches
/// this call through a local. Each invocation builds a fresh formatter.
pub(in crate::wasm::bytecode) fn preset<R: Read + Seek>(
    plan: pattern::Plan,
    with_locale: bool,
    linker: &mut Linker<R>,
) -> (u32, Body) {
    let class = linker.builtin_instance(Formatter.builtin());
    let mut code = Vec::new();
    let mut locals = Vec::new();
    let locale = pattern_locale(with_locale, linker, &mut locals, &mut code);
    code.push(W::I32Const(abi::ISO_LOCAL));
    let import = match plan {
        pattern::Plan::Preset(id) => {
            code.push(W::I32Const(id));
            Import::ZonedPatternPreset
        }
        pattern::Plan::Layout(words) => {
            code.extend(words.map(W::I64Const));
            Import::ZonedPatternLayout
        }
    };
    locale_arguments(locale, linker, &mut code);
    code.push(W::Call(linker.import(import)));
    finish_pattern(locale, linker, &mut code);
    code.push(W::End);
    (class, Body::new(locals, code))
}

fn pattern_locale<R: Read + Seek>(
    with_locale: bool,
    linker: &mut Linker<R>,
    locals: &mut Vec<ValType>,
    code: &mut Vec<W<'static>>,
) -> u32 {
    require_nonnull(0, "pattern", linker, code);
    if with_locale {
        require_nonnull(1, "locale", linker, code);
        1
    } else {
        let slot = 1 + locals.len() as u32;
        locals.push(PAYLOAD);
        code.extend([W::Call(linker.format_locale()), W::LocalSet(slot)]);
        slot
    }
}

fn locale_arguments<R: Read + Seek>(locale: u32, linker: &Linker<R>, code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalGet(locale),
        W::RefCastNonNull(HeapType::Abstract {
            shared: false,
            ty: AbstractHeapType::Struct,
        }),
        W::I32Const(i32::from(linker.classes.target_release())),
    ]);
}

fn finish_pattern<R: Read + Seek>(locale: u32, linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalGet(locale),
        W::RefNull(NULL_REF),
        W::RefNull(NULL_REF),
    ]);
    push_resolver("SMART", linker, code);
    code.push(W::RefNull(NULL_REF));
    decimal::standard(linker, code);
    code.push(W::RefNull(NULL_REF));
    code.push(W::StructNew(linker.builtin_instance(Formatter.builtin())));
}

pub(super) fn of_pattern<R: Read + Seek>(
    with_locale: bool,
    linker: &mut Linker<R>,
    locals: &mut Vec<ValType>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let program = if with_locale { 2 } else { 1 };
    let error = 3;
    locals.push(EXTERN);
    let locale = pattern_locale(with_locale, linker, locals, code);
    locals.push(PAYLOAD);
    let string = linker.runtime_string();
    let chars = linker.classes.load("[C")?;
    code.extend(super::super::standard::text(0, string, chars));
    locale_arguments(locale, linker, code);
    code.extend([
        W::Call(linker.import(Import::ZonedPatternCompile)),
        W::LocalSet(error),
        W::LocalTee(program),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(error),
        W::StructNew(string),
        W::LocalSet(error),
    ]);
    code.extend(exceptions::new_throwable(
        linker.exception(Builtin::IllegalArgumentException),
        W::RefNull(NULL_REF),
        W::LocalGet(error),
        false,
    ));
    code.extend([
        W::Throw(TAG),
        W::End,
        W::I32Const(abi::ISO_LOCAL),
        W::LocalGet(program),
    ]);
    finish_pattern(locale, linker, code);
    Ok(())
}

pub(super) fn override_value<R: Read + Seek>(
    chronology: bool,
    set: bool,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let slot = if chronology {
        CHRONOLOGY
    } else {
        ZONE_OVERRIDE
    };
    field(class, slot, 0, code);
    if !set {
        return Ok(());
    }
    code.extend([
        W::LocalGet(1),
        W::RefEq,
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::Return,
        W::End,
    ]);
    field(class, slot, 0, code);
    code.extend([W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty)]);
    field(class, slot, 0, code);
    code.extend([
        W::LocalGet(1),
        W::Call(virtual_call(
            if chronology {
                Builtin::Object
            } else {
                ZoneId.builtin()
            },
            "equals",
            "(Ljava/lang/Object;)Z",
            linker,
        )?),
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::Return,
        W::End,
        W::End,
    ]);
    field(class, STYLE, 0, code);
    field(class, PROGRAM, 0, code);
    field(class, LOCALE, 0, code);
    if chronology {
        field(class, ZONE_OVERRIDE, 0, code);
        code.push(W::LocalGet(1));
    } else {
        code.push(W::LocalGet(1));
        field(class, CHRONOLOGY, 0, code);
    }
    field(class, RESOLVER, 0, code);
    field(class, fields::FORMAT_FIELDS, 0, code);
    field(class, DECIMAL, 0, code);
    field(class, RESOLVER_FIELDS, 0, code);
    code.push(W::StructNew(class));
    Ok(())
}

pub(super) fn locale<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    field(class, LOCALE, 0, code);
    code.extend([
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        W::Call(linker.format_locale()),
        W::Else,
    ]);
    field(class, LOCALE, 0, code);
    code.push(W::End);
}

pub(super) fn with_locale<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    require_nonnull(1, "locale", linker, code);
    locale(class, linker, code);
    let locale_type = Builtin::Collections(crate::wasm::bytecode::collections::Class::Locale);
    code.extend([
        W::LocalGet(1),
        W::Call(virtual_call(
            locale_type,
            "equals",
            "(Ljava/lang/Object;)Z",
            linker,
        )?),
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::Return,
        W::End,
    ]);
    field(class, STYLE, 0, code);
    field(class, PROGRAM, 0, code);
    code.extend([
        W::LocalGet(1),
        W::RefCastNonNull(HeapType::Abstract {
            shared: false,
            ty: AbstractHeapType::Struct,
        }),
        W::Call(linker.import(Import::ZonedPatternLocale)),
        W::LocalGet(1),
    ]);
    field(class, ZONE_OVERRIDE, 0, code);
    field(class, CHRONOLOGY, 0, code);
    field(class, RESOLVER, 0, code);
    field(class, fields::FORMAT_FIELDS, 0, code);
    field(class, DECIMAL, 0, code);
    field(class, RESOLVER_FIELDS, 0, code);
    code.push(W::StructNew(class));
    Ok(())
}

pub(super) fn calendar_mask<R: Read + Seek>(
    class: u32,
    format: u32,
    application: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.push(W::Block(BlockType::Result(ValType::I32)));
    for (kind, mask) in [
        (local_date::Class::HijrahChronology, pattern::HIJRAH),
        (local_date::Class::JapaneseChronology, pattern::JAPANESE),
        (local_date::Class::MinguoChronology, pattern::MINGUO),
        (local_date::Class::ThaiBuddhistChronology, pattern::THAI),
    ] {
        let ty = linker.classes.load_builtin(kind.builtin());
        field(class, CHRONOLOGY, format, code);
        code.extend([
            W::RefTestNonNull(HeapType::Concrete(ty)),
            W::If(BlockType::Empty),
        ]);
        code.extend([W::I32Const(mask), W::Br(1)]);
        code.push(W::End);
    }
    if application {
        field(class, CHRONOLOGY, format, code);
        code.extend([W::RefIsNull, W::I32Eqz]);
        field(class, CHRONOLOGY, format, code);
        code.extend([
            W::RefTestNonNull(HeapType::Concrete(
                linker.classes.load_builtin(IsoChronology.builtin()),
            )),
            W::I32Eqz,
            W::I32And,
            W::I32Const(pattern::APPLICATION),
            W::I32Mul,
        ]);
    } else {
        code.push(W::I32Const(0));
    }
    code.push(W::End);
}

// A provider can select a built-in name table without adopting its date
// arithmetic. Never call getCalendarType on numeric-only patterns.
pub(super) fn provider_labels<R: Read + Seek>(
    class: u32,
    mask: u32,
    scratch: u32,
    parsing: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    if parsing {
        field(class, CHRONOLOGY, 0, code);
    } else {
        code.extend([
            W::LocalGet(PROVIDER_SOURCE),
            W::Call(instant::static_call(
                class,
                Chronology.builtin(),
                "from",
                "(Ljava/time/temporal/TemporalAccessor;)Ljava/time/chrono/Chronology;",
                linker,
            )?),
            W::LocalTee(scratch),
            W::RefTestNonNull(HeapType::Concrete(
                linker.classes.load_builtin(IsoChronology.builtin()),
            )),
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::LocalGet(mask),
            W::I32Const(pattern::NON_ISO_TEXT),
            W::I32Or,
            W::LocalSet(mask),
            W::End,
            W::LocalGet(scratch),
            W::RefTestNonNull(HeapType::Concrete(
                linker.classes.load_builtin(local_date::Class::JapaneseChronology.builtin()),
            )),
            W::If(BlockType::Empty),
            W::LocalGet(mask),
            W::I32Const(pattern::JAPANESE_ERA),
            W::I32Or,
            W::LocalSet(mask),
            W::End,
            W::LocalGet(scratch),
        ]);
    }
    apply_calendar_labels(mask, scratch, parsing, linker, code)
}

// Consume the Chronology and add its calendar type to a style or field mask.
fn apply_calendar_labels<R: Read + Seek>(
    mask: u32,
    scratch: u32,
    parsing: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.extend([
        W::Call(virtual_call(
            Chronology.builtin(),
            "getCalendarType",
            GET_ID,
            linker,
        )?),
        W::LocalTee(scratch),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    let npe = linker.exception(Builtin::NullPointerException);
    // For parsing, use the JDK 21 cause message on every profile.
    // Formatting still follows the selected JDK's diagnostics.
    let release = linker.classes.target_release();
    if !parsing && release <= 11 {
        code.extend(exceptions::throw_new(npe));
    } else {
        let request = if !parsing && release == 17 {
            "<parameter1>"
        } else {
            "requestID"
        };
        let msg = format!(r#"Cannot invoke "String.equals(Object)" because "{request}" is null"#);
        exceptions::throw_new_with_message(npe, W::Call(concat::word(&msg, linker)), code);
    }
    code.extend([W::End, W::Block(BlockType::Empty)]);
    let equals = virtual_call(Builtin::String, "equals", "(Ljava/lang/Object;)Z", linker)?;
    let starts = virtual_call(
        Builtin::String,
        "startsWith",
        "(Ljava/lang/String;)Z",
        linker,
    )?;
    for (ty, labels) in [
        ("gregory", 0),
        ("gregorian", 0),
        ("iso8601", 0),
        ("roc", pattern::MINGUO),
        ("buddhist", pattern::THAI),
        ("japanese", pattern::JAPANESE),
        ("islamic", pattern::HIJRAH),
    ] {
        code.extend([
            W::LocalGet(scratch),
            W::Call(concat::word(ty, linker)),
            W::Call(if ty == "islamic" { starts } else { equals }),
            W::If(BlockType::Empty),
            W::LocalGet(mask),
            W::I32Const(labels << pattern::TEXT_SHIFT),
            W::I32Or,
            W::LocalSet(mask),
            W::Br(1),
            W::End,
        ]);
    }
    code.extend([
        W::LocalGet(mask),
        W::I32Const(pattern::UNKNOWN_TEXT),
        W::I32Or,
        W::LocalSet(mask),
        W::End,
    ]);
    Ok(())
}

pub(super) fn parse_input<R: Read + Seek>(
    format: u32,
    calendar_slot: Option<u32>,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let class = linker.classes.load_builtin(Formatter.builtin());
    field(class, STYLE, format, code);
    field(class, PROGRAM, format, code);
    field(class, RESOLVER, format, code);
    code.push(W::Call(virtual_call(
        Builtin::Enum,
        "ordinal",
        "()I",
        linker,
    )?));
    // Use the same high bits as the formatting availability mask.
    if let Some(slot) = calendar_slot {
        code.push(W::LocalGet(slot));
    } else {
        calendar_mask(class, format, false, linker, code);
    }
    code.push(W::I32Or);
    zone_text(
        |code| field(class, ZONE_OVERRIDE, format, code),
        linker,
        code,
    )
}

pub(super) fn zone_text<R: Read + Seek>(
    receiver: impl Fn(&mut Vec<W<'static>>),
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let string = linker.runtime_string();
    receiver(code);
    code.extend([
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        W::RefNull(NULL_REF),
        W::Else,
    ]);
    receiver(code);
    code.extend([
        W::Call(zone_id_call(linker)?),
        cast(string),
        W::StructGet {
            struct_type_index: string,
            field_index: 0,
        },
        W::End,
        W::RefCastNullable(ARRAY_HEAP),
    ]);
    Ok(())
}

pub(super) const TEXT: u32 = 3;
pub(super) const STATUS: u32 = 4;
const AVAILABLE: u32 = 5;
const SECONDS_LOCAL: u32 = 6;
const NANOS_LOCAL: u32 = 7;
const OFFSET_LOCAL: u32 = 8;
const ZONE_LOCAL: u32 = 9;
const TIME_LOCAL: u32 = 10;
const PARSED_SOURCE: u32 = 11;
pub(super) const PROVIDER_SOURCE: u32 = 12;

/// Share the field extraction used by DateTimeFormatter without constructing
/// guest formatter objects for every element of a MessageFormat pattern.
pub(in crate::wasm::bytecode) fn message_temporal<R: Read + Seek>(
    linker: &mut Linker<R>,
) -> Result<(crate::wasm::bytecode::Signature, Body)> {
    use crate::wasm::bytecode::text;
    let signature =
        linker.signature("(Ljava/text/MessageFormat;Ljava/lang/Object;I)Ljava/lang/String;")?;
    let mut code = vec![W::LocalGet(1)];
    let accessor = linker
        .classes
        .load_builtin(Builtin::Temporal(temporal::Class::Accessor));
    linker.type_test(accessor, &mut code);
    code.extend([W::I32Eqz, W::If(BlockType::Empty)]);
    exceptions::throw_new_with_message(
        linker.exception(Builtin::IllegalArgumentException),
        W::Call(concat::word(
            "Format target must implement TemporalAccessor",
            linker,
        )),
        &mut code,
    );
    let instant = linker.classes.load_builtin(Builtin::Instant);
    code.extend([
        W::End,
        W::LocalGet(1),
        W::RefTestNonNull(HeapType::Concrete(instant)),
        W::If(BlockType::Empty),
    ]);
    field(instant, instant::SECONDS, 1, &mut code);
    code.push(W::LocalSet(SECONDS_LOCAL));
    field(instant, instant::NANOS, 1, &mut code);
    code.extend([
        W::LocalSet(NANOS_LOCAL),
        W::I32Const(crate::wasm::archive_runtime::message_format::INSTANT_ONLY),
        W::LocalSet(AVAILABLE),
        W::Else,
    ]);
    source(linker, &mut code);
    code.push(W::End);
    let class = linker.builtin_instance(Builtin::Text(text::Class::MessageFormat));
    field(class, text::message::PROGRAM, 0, &mut code);
    code.push(W::RefAsNonNull);
    empty_chars(linker, &mut code)?;
    code.extend([
        W::LocalGet(2),
        W::LocalGet(SECONDS_LOCAL),
        W::LocalGet(NANOS_LOCAL),
        W::LocalGet(OFFSET_LOCAL),
    ]);
    zone_text(|code| code.push(W::LocalGet(ZONE_LOCAL)), linker, &mut code)?;
    code.extend([
        W::LocalGet(AVAILABLE),
        W::Call(linker.import(Import::MessageTemporal)),
        W::LocalSet(STATUS),
        W::StructNew(linker.runtime_string()),
        W::LocalSet(TEXT),
    ]);
    for (status, kind) in [
        (1, Builtin::DateTimeException),
        (2, UnsupportedField.builtin()),
    ] {
        code.extend([
            W::LocalGet(STATUS),
            W::I32Const(status),
            W::I32Eq,
            W::If(BlockType::Empty),
        ]);
        code.extend(exceptions::new_throwable(
            linker.exception(kind),
            W::RefNull(NULL_REF),
            W::LocalGet(TEXT),
            false,
        ));
        code.push(W::LocalSet(ZONE_LOCAL));
        code.extend(exceptions::new_throwable(
            linker.exception(Builtin::IllegalArgumentException),
            W::LocalGet(ZONE_LOCAL),
            W::LocalGet(TEXT),
            true,
        ));
        code.extend([W::Throw(TAG), W::End]);
    }
    code.extend([W::LocalGet(TEXT), W::End]);
    Ok((
        signature,
        Body::new(
            [
                PAYLOAD,
                ValType::I32,
                ValType::I32,
                ValType::I64,
                ValType::I32,
                ValType::I32,
                PAYLOAD,
                ValType::I64,
            ],
            code,
        ),
    ))
}

fn render_arguments<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.extend([
        W::LocalGet(SECONDS_LOCAL),
        W::LocalGet(NANOS_LOCAL),
        W::LocalGet(OFFSET_LOCAL),
    ]);
    zone_text(|code| code.push(W::LocalGet(ZONE_LOCAL)), linker, code)?;
    code.extend([W::LocalGet(AVAILABLE), W::LocalGet(PARSED_SOURCE)]);
    Ok(())
}

pub(super) fn render<R: Read + Seek>(
    class: u32,
    append: Option<u32>,
    linker: &mut Linker<R>,
    locals: &mut Vec<ValType>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    locals.extend([
        ValType::I32,
        ValType::I64,
        ValType::I32,
        ValType::I32,
        PAYLOAD,
        ValType::I64,
        EXTERN,
        PAYLOAD,
    ]);
    if append.is_some() {
        field(class, ZONE_OVERRIDE, 0, code);
        code.push(W::LocalSet(ZONE_LOCAL));
    } else {
        field(class, PROGRAM, 0, code);
        code.push(W::RefIsNull);
        field(class, ZONE_OVERRIDE, 0, code);
        code.extend([W::LocalTee(ZONE_LOCAL), W::RefIsNull, W::I32And, W::I32Eqz]);
        // Fixed ISO formatters can have a non-ISO override on an ordinary LocalDate.
        field(class, CHRONOLOGY, 0, code);
        let iso_class = linker.classes.load_builtin(IsoChronology.builtin());
        code.extend([
            W::RefTestNullable(HeapType::Concrete(iso_class)),
            W::I32Eqz,
            W::I32Or,
        ]);
        // Optional offsets depend on the fields exposed by the source temporal.
        field(class, STYLE, 0, code);
        code.extend([W::I32Const(abi::ISO_OPTIONAL_DATE), W::I32GeS, W::I32Or]);
        // Unknown ChronoLocalDate implementations have no built-in payload layout.
        // The fixed ISO fast path only knows LocalDate and ZonedDateTime.
        for owner in [local_date::Class::Date.builtin(), Zoned.builtin()] {
            code.extend([
                W::LocalGet(1),
                W::RefTestNonNull(HeapType::Concrete(linker.classes.load_builtin(owner))),
            ]);
        }
        code.extend([W::I32Or, W::I32Eqz, W::I32Or, W::If(BlockType::Empty)]);
    }
    adjust_temporal(class, linker, code)?;
    let parsed = linker.classes.load_builtin(Parsed.builtin());
    code.extend([
        W::LocalGet(1),
        W::RefTestNonNull(HeapType::Concrete(parsed)),
        W::If(BlockType::Empty),
    ]);
    field(parsed, 0, 1, code);
    code.extend([
        W::LocalTee(PARSED_SOURCE),
        W::RefAsNonNull,
        W::Call(linker.import(Import::ZonedTemporalParts)),
        W::LocalSet(AVAILABLE),
        W::LocalSet(OFFSET_LOCAL),
        W::LocalSet(NANOS_LOCAL),
        W::LocalSet(SECONDS_LOCAL),
        W::LocalGet(ZONE_LOCAL),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    field(parsed, 1, 1, code);
    code.extend([W::LocalSet(ZONE_LOCAL), W::End]);
    field(parsed, parsed::PROVIDER_DATE, 1, code);
    code.extend([
        W::LocalTee(PROVIDER_SOURCE),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    enable(pattern::APPLICATION, code);
    code.extend([W::End, W::Else]);
    source(linker, code);
    provider_temporal(linker, code)?;
    code.push(W::End);
    // A formatter override replaces the source calendar, including explicit ISO.
    field(class, CHRONOLOGY, 0, code);
    code.extend([
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    // Converting a partial ISO date into another calendar requires an epoch day.
    field(class, CHRONOLOGY, 0, code);
    code.extend([
        W::RefTestNonNull(HeapType::Concrete(linker.classes.load_builtin(IsoChronology.builtin()))),
        W::I32Eqz,
        W::LocalGet(AVAILABLE),
        W::I32Const(pattern::YEAR_ONLY | pattern::YEAR_MONTH | pattern::MONTH_DAY),
        W::I32And,
    ]);
    for kind in [local_date::Class::Month, local_date::Class::DayOfWeek] {
        code.extend([
            W::LocalGet(1),
            W::RefTestNonNull(HeapType::Concrete(linker.classes.load_builtin(kind.builtin()))),
            W::I32Or,
        ]);
    }
    code.extend([W::I32Eqz, W::I32Eqz, W::I32And, W::If(BlockType::Empty)]);
    exceptions::throw_new_with_message(
        linker.exception(Builtin::DateTimeException),
        W::Call(concat::word("Unable to apply override chronology to an incomplete date", linker)),
        code,
    );
    code.extend([
        W::End,
        W::LocalGet(AVAILABLE),
        W::I32Const(!(pattern::CALENDAR | pattern::APPLICATION)),
        W::I32And,
        W::LocalSet(AVAILABLE),
    ]);
    code.push(W::LocalGet(AVAILABLE));
    calendar_mask(class, 0, true, linker, code);
    code.extend([W::I32Or, W::LocalSet(AVAILABLE)]);
    provider_override(class, linker, code)?;
    // Zero calendar bits can mean ISO or no chronology. An instant with
    // a zone override has already become a ZonedDateTime above.
    code.push(W::Else);
    for owner in [
        Builtin::Instant,
        Builtin::LocalTime,
        OffsetTime.builtin(),
        ZoneOffset.builtin(),
        local_date::Class::DayOfWeek.builtin(),
    ] {
        code.extend([
            W::LocalGet(1),
            W::RefTestNonNull(HeapType::Concrete(linker.classes.load_builtin(owner))),
            W::If(BlockType::Empty),
        ]);
        enable(pattern::NO_CHRONOLOGY, code);
        code.push(W::End);
    }
    code.push(W::End);
    // An arbitrary TemporalAccessor need not expose a complete date or time.
    // Ask it for each requested field, preserving optional sections.
    code.extend([
        W::LocalGet(AVAILABLE),
        // DayOfWeek has no chronology, but still supplies temporal fields.
        W::I32Const(!(pattern::ZONE | pattern::NO_CHRONOLOGY)),
        W::I32And,
        W::I32Eqz,
        W::LocalGet(PARSED_SOURCE),
        W::RefIsNull,
        W::I32And,
        W::If(BlockType::Empty),
        W::LocalGet(1),
        W::LocalSet(PROVIDER_SOURCE),
        W::LocalGet(ZONE_LOCAL),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(1),
        W::Call(instant::static_call(
            class, Queries.builtin(), "zoneId", "()Ljava/time/temporal/TemporalQuery;", linker,
        )?),
        W::Call(virtual_call(
            Builtin::Temporal(temporal::Class::Accessor), "query",
            "(Ljava/time/temporal/TemporalQuery;)Ljava/lang/Object;", linker,
        )?),
        W::LocalTee(ZONE_LOCAL),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    enable(pattern::ZONE, code);
    code.extend([W::End, W::End]);
    enable(pattern::ACCESSOR, code);
    code.push(W::End);
    if append.is_none() {
        field(class, fields::FORMAT_FIELDS, 0, code);
        code.extend([
            W::RefIsNull,
            W::LocalGet(AVAILABLE),
            W::I32Const(pattern::APPLICATION),
            W::I32And,
            W::I32Eqz,
        ]);
        // ISO week dates are computed from the epoch day rather than Y/M/D.
        field(class, STYLE, 0, code);
        code.extend([
            W::I32Const(abi::ISO_WEEK_DATE),
            W::I32Eq,
            W::I32Or,
            W::I32And,
            W::LocalGet(AVAILABLE),
            W::I32Const(pattern::ACCESSOR),
            W::I32And,
            W::I32Eqz,
            W::I32And,
            W::If(BlockType::Empty),
        ]);
        empty_chars(linker, code)?;
        field(class, STYLE, 0, code);
        field(class, PROGRAM, 0, code);
        render_arguments(linker, code)?;
        code.extend([
            W::Call(linker.import(Import::ZonedPatternFormatFrom)),
            W::LocalSet(STATUS),
            W::StructNew(linker.runtime_string()),
            W::LocalSet(TEXT),
            W::Else,
        ]);
    }
    render_arguments(linker, code)?;
    fields::render(class, append, linker, locals, code)?;
    if append.is_none() {
        code.push(W::End);
    }
    code.extend([
        W::LocalGet(STATUS),
        W::I32Const(pattern::QUERY_FAILURE),
        W::I32Eq,
        W::If(BlockType::Empty),
        W::LocalGet(TEXT),
        W::Call(concat::word(" ", linker)),
        W::LocalGet(1),
        W::Call(linker.object_to_string()?),
        W::Call(linker.concatenate_strings(3)),
        W::LocalSet(TEXT),
    ]);
    for (slot, label) in [(CHRONOLOGY, " with chronology "), (ZONE_OVERRIDE, " with zone ")] {
        field(class, slot, 0, code);
        code.extend([
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::LocalGet(TEXT),
            W::Call(concat::word(label, linker)),
        ]);
        field(class, slot, 0, code);
        code.extend([
            W::Call(linker.object_to_string()?),
            W::Call(linker.concatenate_strings(3)),
            W::LocalSet(TEXT),
            W::End,
        ]);
    }
    code.extend([W::I32Const(1), W::LocalSet(STATUS), W::End]);
    for (status, class) in [
        (1, Builtin::DateTimeException),
        (2, UnsupportedField.builtin()),
        (pattern::FORMAT_OVERFLOW, Builtin::ArithmeticException),
    ] {
        code.extend([
            W::LocalGet(STATUS),
            W::I32Const(status),
            W::I32Eq,
            W::If(BlockType::Empty),
        ]);
        code.extend(exceptions::new_throwable(
            linker.exception(class),
            W::RefNull(NULL_REF),
            W::LocalGet(TEXT),
            false,
        ));
        code.extend([W::Throw(TAG), W::End]);
    }
    if let Some(append) = append {
        code.extend([W::LocalGet(2), W::LocalGet(TEXT), W::Call(append), W::Drop, W::Return]);
    } else {
        code.extend([W::LocalGet(TEXT), W::Return, W::End]);
    }
    Ok(())
}

// Values supplied by applications expose the date through interfaces.
// Do not inspect the layout of the provider's objects. The temporary TEXT
// local is free until the formatter starts writing the output.
fn provider_temporal<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let date = local_date::Class::Chrono.builtin();
    let stamp = Builtin::ChronoLocalDateTime;
    let zoned = Chrono.builtin();
    let offset = linker.classes.load_builtin(ZoneOffset.builtin());
    let time = linker.classes.load_builtin(Builtin::LocalTime);
    code.extend([
        W::Block(BlockType::Empty),
        W::LocalGet(AVAILABLE),
        W::I32Const(pattern::DATE | pattern::TIME),
        W::I32And,
        W::BrIf(0),
    ]);
    let test = |kind, linker: &mut Linker<R>, code: &mut Vec<W<'static>>| {
        code.push(W::LocalGet(1));
        let ty = linker.classes.load_builtin(kind);
        linker.type_test(ty, code);
    };
    test(date, linker, code);
    code.extend([
        W::If(BlockType::Empty),
        W::LocalGet(1),
        W::LocalSet(PROVIDER_SOURCE),
        W::Else,
    ]);
    test(zoned, linker, code);
    code.extend([
        W::If(BlockType::Empty),
        W::LocalGet(ZONE_LOCAL),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(1),
        W::LocalGet(ZONE_LOCAL),
        W::Call(virtual_call(
            zoned,
            "withZoneSameInstant",
            "(Ljava/time/ZoneId;)Ljava/time/chrono/ChronoZonedDateTime;",
            linker,
        )?),
        W::LocalSet(1),
        W::End,
        W::LocalGet(1),
        W::Call(virtual_call(zoned, "getZone", GET_ZONE, linker)?),
        W::LocalSet(ZONE_LOCAL),
        W::LocalGet(1),
        W::Call(virtual_call(zoned, "getOffset", GET_OFFSET, linker)?),
        cast(offset),
        W::StructGet {
            struct_type_index: offset,
            field_index: TOTAL_SECONDS,
        },
        W::LocalSet(OFFSET_LOCAL),
        W::LocalGet(1),
        W::Call(virtual_call(
            zoned,
            "toLocalDateTime",
            "()Ljava/time/chrono/ChronoLocalDateTime;",
            linker,
        )?),
        W::LocalSet(TEXT),
    ]);
    enable(pattern::ZONE | pattern::OFFSET, code);
    code.push(W::Else);
    test(stamp, linker, code);
    code.extend([
        W::I32Eqz,
        W::BrIf(2),
        W::LocalGet(1),
        W::LocalSet(TEXT),
        W::End,
        W::LocalGet(TEXT),
        W::Call(virtual_call(
            stamp,
            "toLocalDate",
            "()Ljava/time/chrono/ChronoLocalDate;",
            linker,
        )?),
        W::LocalSet(PROVIDER_SOURCE),
        W::LocalGet(TEXT),
        W::Call(virtual_call(
            stamp,
            "toLocalTime",
            "()Ljava/time/LocalTime;",
            linker,
        )?),
    ]);
    read_time(time, code);
    code.extend([
        W::End,
        W::LocalGet(PROVIDER_SOURCE),
        W::Call(virtual_call(date, "toEpochDay", "()J", linker)?),
        W::I64Const(abi::DAY_SECONDS),
        W::I64Mul,
        W::LocalGet(SECONDS_LOCAL),
        W::I64Add,
        W::LocalGet(OFFSET_LOCAL),
        W::I64ExtendI32S,
        W::I64Sub,
        W::LocalSet(SECONDS_LOCAL),
    ]);
    // A ChronoLocalDateTime can wrap a built-in date. Keep its calendar
    // for era and month names and skip callbacks for those dates.
    for (kind, mask) in CALENDAR_DATES
        .into_iter()
        .chain([(local_date::Class::Date, pattern::DATE)])
    {
        let ty = linker.classes.load_builtin(kind.builtin());
        code.extend([
            W::LocalGet(PROVIDER_SOURCE),
            W::RefTestNonNull(HeapType::Concrete(ty)),
            W::If(BlockType::Empty),
        ]);
        enable(mask, code);
        code.extend([W::Br(1), W::End]);
    }
    enable(pattern::DATE | pattern::APPLICATION, code);
    code.push(W::End);
    Ok(())
}

// A chronology override converts complete dates only when the calendars
// differ. Time, offset and zone still belong to the original accessor.
fn provider_override<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.extend([
        W::LocalGet(AVAILABLE),
        W::I32Const(pattern::APPLICATION),
        W::I32And,
        W::If(BlockType::Empty),
        W::LocalGet(AVAILABLE),
        W::I32Const(pattern::DATE),
        W::I32And,
        W::If(BlockType::Empty),
    ]);
    field(class, CHRONOLOGY, 0, code);
    code.extend([
        W::LocalGet(1),
        W::Call(instant::static_call(
            class,
            Chronology.builtin(),
            "from",
            "(Ljava/time/temporal/TemporalAccessor;)Ljava/time/chrono/Chronology;",
            linker,
        )?),
        W::Call(virtual_call(
            Builtin::Object,
            "equals",
            "(Ljava/lang/Object;)Z",
            linker,
        )?),
        W::If(BlockType::Result(PAYLOAD)),
        W::LocalGet(1),
        W::Else,
    ]);
    field(class, CHRONOLOGY, 0, code);
    code.extend([
        W::LocalGet(1),
        W::Call(virtual_call(
            Chronology.builtin(),
            "date",
            "(Ljava/time/temporal/TemporalAccessor;)Ljava/time/chrono/ChronoLocalDate;",
            linker,
        )?),
        W::End,
        W::LocalSet(PROVIDER_SOURCE),
        W::Else,
        W::LocalGet(AVAILABLE),
        W::I32Const(!pattern::APPLICATION),
        W::I32And,
        W::LocalSet(AVAILABLE),
        W::End,
        W::End,
    ]);
    Ok(())
}

fn adjust_temporal<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let instant = linker.classes.load_builtin(Builtin::Instant);
    let zoned = linker.classes.load_builtin(Zoned.builtin());
    let offset_date = linker.classes.load_builtin(OffsetDateTime.builtin());
    let offset_time = linker.classes.load_builtin(OffsetTime.builtin());
    let offset = linker.classes.load_builtin(ZoneOffset.builtin());
    code.extend([
        W::LocalGet(ZONE_LOCAL),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        // Without a date, OffsetTime cannot be shifted to a different fixed offset.
        W::LocalGet(1),
        W::RefTestNonNull(HeapType::Concrete(offset_time)),
        W::If(BlockType::Empty),
        W::LocalGet(ZONE_LOCAL),
        W::Call(virtual_call(ZoneId.builtin(), "normalized", GET_ZONE, linker)?),
        W::LocalTee(TEXT),
        W::RefTestNonNull(HeapType::Concrete(offset)),
        W::If(BlockType::Empty),
    ]);
    field(offset, TOTAL_SECONDS, TEXT, code);
    field(offset_time, offset_values::CLOCK_OFFSET, 1, code);
    code.extend([
        cast(offset),
        W::StructGet { struct_type_index: offset, field_index: TOTAL_SECONDS },
        W::I32Ne,
        W::If(BlockType::Empty),
    ]);
    exceptions::throw_new_with_message(
        linker.exception(Builtin::DateTimeException),
        W::Call(concat::word("Unable to apply override zone with a different offset", linker)),
        code,
    );
    code.extend([W::End, W::End, W::End]);
    code.extend([
        W::LocalGet(1),
        W::RefTestNonNull(HeapType::Concrete(instant)),
        W::If(BlockType::Empty),
    ]);
    let at = instant::static_call(
        class,
        Zoned.builtin(),
        "ofInstant",
        "(Ljava/time/Instant;Ljava/time/ZoneId;)Ljava/time/ZonedDateTime;",
        linker,
    )?;
    code.extend([
        W::LocalGet(1),
        W::LocalGet(ZONE_LOCAL),
        W::Call(at),
        W::LocalSet(1),
        W::Else,
    ]);
    code.extend([
        W::LocalGet(1),
        W::RefTestNonNull(HeapType::Concrete(zoned)),
        W::If(BlockType::Empty),
    ]);
    let with_zone = virtual_call(
        Zoned.builtin(),
        "withZoneSameInstant",
        "(Ljava/time/ZoneId;)Ljava/time/ZonedDateTime;",
        linker,
    )?;
    let offset_with_zone = virtual_call(
        OffsetDateTime.builtin(),
        "atZoneSameInstant",
        "(Ljava/time/ZoneId;)Ljava/time/ZonedDateTime;",
        linker,
    )?;
    code.extend([
        W::LocalGet(1),
        W::LocalGet(ZONE_LOCAL),
        W::Call(with_zone),
        W::LocalSet(1),
        W::Else,
        W::LocalGet(1),
        W::RefTestNonNull(HeapType::Concrete(offset_date)),
        W::If(BlockType::Empty),
        W::LocalGet(1),
        W::LocalGet(ZONE_LOCAL),
        W::Call(offset_with_zone),
        W::LocalSet(1),
        W::End,
        W::End,
        W::End,
        W::End,
    ]);
    Ok(())
}

const CALENDAR_DATES: [(local_date::Class, i32); 4] = [
    (
        local_date::Class::HijrahDate,
        pattern::DATE | pattern::HIJRAH,
    ),
    (
        local_date::Class::JapaneseDate,
        pattern::DATE | pattern::JAPANESE,
    ),
    (
        local_date::Class::MinguoDate,
        pattern::DATE | pattern::MINGUO,
    ),
    (
        local_date::Class::ThaiBuddhistDate,
        pattern::DATE | pattern::THAI,
    ),
];

fn source<R: Read + Seek>(linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    let instant = linker.classes.load_builtin(Builtin::Instant);
    code.extend([
        W::LocalGet(1),
        W::RefTestNonNull(HeapType::Concrete(instant)),
        W::If(BlockType::Empty),
    ]);
    field(instant, SECONDS, 1, code);
    code.push(W::LocalSet(SECONDS_LOCAL));
    field(instant, NANOS, 1, code);
    code.extend([
        W::LocalSet(NANOS_LOCAL),
        W::I32Const(pattern::INSTANT),
        W::LocalSet(AVAILABLE),
        W::End,
    ]);
    let zoned = linker.classes.load_builtin(Zoned.builtin());
    let offset_date = linker.classes.load_builtin(OffsetDateTime.builtin());
    let offset_time = linker.classes.load_builtin(OffsetTime.builtin());
    let offset = linker.classes.load_builtin(ZoneOffset.builtin());
    let date = linker
        .classes
        .load_builtin(Builtin::LocalDate(local_date::Class::Date));
    let time = linker.classes.load_builtin(Builtin::LocalTime);
    let date_time = linker.classes.load_builtin(Builtin::LocalDateTime);
    code.extend([
        W::LocalGet(1),
        W::RefTestNonNull(HeapType::Concrete(zoned)),
        W::If(BlockType::Empty),
    ]);
    field(zoned, SECONDS, 1, code);
    code.push(W::LocalSet(SECONDS_LOCAL));
    field(zoned, NANOS, 1, code);
    code.push(W::LocalSet(NANOS_LOCAL));
    offset_value(zoned, 1, linker, code);
    code.push(W::LocalSet(OFFSET_LOCAL));
    field(zoned, ZONE, 1, code);
    code.extend([
        W::LocalSet(ZONE_LOCAL),
        W::I32Const(pattern::DATE | pattern::TIME | pattern::ZONE | pattern::OFFSET),
        W::LocalSet(AVAILABLE),
        W::Else,
    ]);
    code.extend([
        W::LocalGet(1),
        W::RefTestNonNull(HeapType::Concrete(date_time)),
        W::If(BlockType::Empty),
    ]);
    field(date_time, 0, 1, code);
    read_date(date, code);
    field(date_time, 1, 1, code);
    read_time(time, code);
    code.push(W::Else);
    code.extend([
        W::LocalGet(1),
        W::RefTestNonNull(HeapType::Concrete(date)),
        W::If(BlockType::Empty),
        W::LocalGet(1),
    ]);
    read_date(date, code);
    code.extend([
        W::Else,
        W::LocalGet(1),
        W::RefTestNonNull(HeapType::Concrete(time)),
        W::If(BlockType::Empty),
        W::LocalGet(1),
    ]);
    read_time(time, code);
    code.extend([W::End, W::End, W::End, W::End]);
    for (kind, mask) in CALENDAR_DATES.into_iter().chain([
        (local_date::Class::Year, pattern::YEAR_ONLY),
        (local_date::Class::YearMonth, pattern::YEAR_MONTH),
        (local_date::Class::MonthDay, pattern::MONTH_DAY),
    ]) {
        let class = linker.classes.load_builtin(kind.builtin());
        code.extend([
            W::LocalGet(1),
            W::RefTestNonNull(HeapType::Concrete(class)),
            W::If(BlockType::Empty),
        ]);
        field(class, 0, 1, code);
        code.extend([
            W::I64Const(abi::DAY_SECONDS),
            W::I64Mul,
            W::LocalSet(SECONDS_LOCAL),
            W::I32Const(mask),
            W::LocalSet(AVAILABLE),
            W::End,
        ]);
    }
    code.extend([
        W::LocalGet(1),
        W::RefTestNonNull(HeapType::Concrete(offset_date)),
        W::If(BlockType::Empty),
    ]);
    field(offset_date, SECONDS, 1, code);
    code.push(W::LocalSet(SECONDS_LOCAL));
    field(offset_date, NANOS, 1, code);
    code.push(W::LocalSet(NANOS_LOCAL));
    offset_value(offset_date, 1, linker, code);
    code.push(W::LocalSet(OFFSET_LOCAL));
    enable(pattern::DATE | pattern::TIME | pattern::OFFSET, code);
    code.extend([
        W::Else,
        W::LocalGet(1),
        W::RefTestNonNull(HeapType::Concrete(offset_time)),
        W::If(BlockType::Empty),
    ]);
    field(offset_time, offset_values::CLOCK_TIME, 1, code);
    read_time(time, code);
    field(offset_time, offset_values::CLOCK_OFFSET, 1, code);
    code.extend([
        cast(offset),
        W::StructGet {
            struct_type_index: offset,
            field_index: TOTAL_SECONDS,
        },
        W::LocalSet(OFFSET_LOCAL),
        W::LocalGet(SECONDS_LOCAL),
        W::LocalGet(OFFSET_LOCAL),
        W::I64ExtendI32S,
        W::I64Sub,
        W::LocalSet(SECONDS_LOCAL),
    ]);
    enable(pattern::OFFSET, code);
    code.extend([
        W::End,
        W::End,
        W::LocalGet(1),
        W::RefTestNonNull(HeapType::Concrete(offset)),
        W::If(BlockType::Empty),
    ]);
    field(offset, TOTAL_SECONDS, 1, code);
    code.push(W::LocalSet(OFFSET_LOCAL));
    enable(pattern::OFFSET, code);
    code.extend([
        W::End,
        W::LocalGet(ZONE_LOCAL),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    enable(pattern::ZONE, code);
    code.push(W::End);
}

fn read_date(class: u32, code: &mut Vec<W<'static>>) {
    code.extend([
        cast(class),
        W::StructGet {
            struct_type_index: class,
            field_index: 0,
        },
        W::I64Const(abi::DAY_SECONDS),
        W::I64Mul,
        W::LocalSet(SECONDS_LOCAL),
    ]);
    enable(pattern::DATE, code);
}

fn read_time(class: u32, code: &mut Vec<W<'static>>) {
    const NANO: i64 = 1_000_000_000;
    code.extend([
        cast(class),
        W::StructGet {
            struct_type_index: class,
            field_index: 0,
        },
        W::LocalTee(TIME_LOCAL),
        W::I64Const(NANO),
        W::I64RemU,
        W::I32WrapI64,
        W::LocalSet(NANOS_LOCAL),
        W::LocalGet(TIME_LOCAL),
        W::I64Const(NANO),
        W::I64DivU,
        W::LocalGet(SECONDS_LOCAL),
        W::I64Add,
        W::LocalSet(SECONDS_LOCAL),
    ]);
    enable(pattern::TIME, code);
}

fn enable(fields: i32, code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalGet(AVAILABLE),
        W::I32Const(fields),
        W::I32Or,
        W::LocalSet(AVAILABLE),
    ]);
}

pub(super) const FACTORY: &str =
    "(Ljava/time/format/FormatStyle;)Ljava/time/format/DateTimeFormatter;";
#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Localized {
    Date,
    Time,
    Both,
    Pair,
    Pattern,
}

impl Localized {
    pub(super) fn emit<R: Read + Seek>(
        self,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        let ordinal = virtual_call(Builtin::Enum, "ordinal", "()I", linker)?;
        let locale = match self {
            Self::Pair => 2,
            Self::Pattern => 3,
            _ => 1,
        };
        if matches!(self, Self::Pattern) {
            require_nonnull(2, "chrono", linker, code);
            require_nonnull(3, "locale", linker, code);
            code.extend([
                W::LocalGet(0),
                W::RefIsNull,
                W::LocalGet(1),
                W::RefIsNull,
                W::I32And,
                W::If(BlockType::Empty),
            ]);
            throw_message(
                Builtin::IllegalArgumentException,
                concat::word("Either dateStyle or timeStyle must be non-null", linker),
                linker,
                code,
            );
            code.push(W::End);
            empty_chars(linker, code)?;
        } else {
            match self {
                Self::Pair => {
                    require_nonnull(0, "dateStyle", linker, code);
                    require_nonnull(1, "timeStyle", linker, code);
                }
                Self::Both => require_nonnull(0, "dateTimeStyle", linker, code),
                Self::Date => require_nonnull(0, "dateStyle", linker, code),
                Self::Time => require_nonnull(0, "timeStyle", linker, code),
                Self::Pattern => unreachable!(),
            }
            code.extend([
                W::I32Const(abi::ISO_LOCAL),
                W::Call(linker.format_locale()),
                W::LocalSet(locale),
            ]);
        }
        code.extend([
            W::LocalGet(locale),
            W::RefCastNonNull(HeapType::Abstract {
                shared: false,
                ty: AbstractHeapType::Struct,
            }),
            W::I32Const(i32::from(linker.classes.target_release())),
        ]);
        // The first eight slots hold individual styles. Pairs follow in date-major order.
        let pair = |time| {
            [
                W::LocalGet(0),
                W::Call(ordinal),
                W::I32Const(4),
                W::I32Mul,
                W::I32Const(8),
                W::I32Add,
                W::LocalGet(time),
                W::Call(ordinal),
                W::I32Add,
            ]
        };
        match self {
            Self::Pattern => {
                code.extend([
                    W::LocalGet(1),
                    W::RefIsNull,
                    W::If(BlockType::Result(ValType::I32)),
                    W::LocalGet(0),
                    W::Call(ordinal),
                    W::Else,
                    W::LocalGet(0),
                    W::RefIsNull,
                    W::If(BlockType::Result(ValType::I32)),
                    W::LocalGet(1),
                    W::Call(ordinal),
                    W::I32Const(4),
                    W::I32Add,
                    W::Else,
                ]);
                code.extend(pair(1));
                code.extend([W::End, W::End]);
                if linker.classes.target_release() >= 21 {
                    // Slot 2 is free once the chronology has been loaded.
                    code.extend([W::LocalSet(4), W::LocalGet(2)]);
                    apply_calendar_labels(4, 2, false, linker, code)?;
                    code.push(W::LocalGet(4));
                }
                code.extend([
                    W::Call(linker.import(Import::ZonedLocalizedPattern)),
                    W::StructNew(linker.runtime_string()),
                ]);
                return Ok(vec![ValType::I32]);
            }
            Self::Pair => code.extend(pair(1)),
            Self::Both => code.extend(pair(0)),
            Self::Date => code.extend([W::LocalGet(0), W::Call(ordinal)]),
            Self::Time => {
                code.extend([W::LocalGet(0), W::Call(ordinal), W::I32Const(4), W::I32Add])
            }
        }
        code.extend([
            W::Call(linker.import(Import::ZonedLocalized)),
            W::LocalGet(locale),
            W::RefNull(NULL_REF),
        ]);
        iso(linker, code);
        push_resolver("SMART", linker, code);
        code.push(W::RefNull(NULL_REF));
        decimal::standard(linker, code);
        code.push(W::RefNull(NULL_REF));
        code.push(W::StructNew(linker.builtin_instance(Formatter.builtin())));
        Ok(vec![PAYLOAD])
    }
}
