//! Java DateTimeFormatterBuilder operations over an owned native pattern.

mod directives;
use super::*;
use wasm_encoder::{AbstractHeapType, RefType};

pub(super) const FIELDS: &[ValType] = &[ValType::Ref(RefType::EXTERNREF), PAYLOAD];
const STATE: u32 = 0;
const BUILDER: &str = "()Ljava/time/format/DateTimeFormatterBuilder;";
const PATTERN: &str = "(Ljava/lang/String;)Ljava/time/format/DateTimeFormatterBuilder;";
const CHAR: &str = "(C)Ljava/time/format/DateTimeFormatterBuilder;";
const FORMATTED: &str = "()Ljava/time/format/DateTimeFormatter;";
const LOCALIZED: &str = "(Ljava/util/Locale;)Ljava/time/format/DateTimeFormatter;";
const COMPOSE: &str =
    "(Ljava/time/format/DateTimeFormatter;)Ljava/time/format/DateTimeFormatterBuilder;";
const VALUE: &str =
    "(Ljava/time/temporal/TemporalField;)Ljava/time/format/DateTimeFormatterBuilder;";
const FIXED: &str =
    "(Ljava/time/temporal/TemporalField;I)Ljava/time/format/DateTimeFormatterBuilder;";
const FRACTION: &str =
    "(Ljava/time/temporal/TemporalField;IIZ)Ljava/time/format/DateTimeFormatterBuilder;";

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Directive(i32, bool),
    Skeleton(bool),
    Init,
    Insensitive(bool),
    Append { pattern: bool, character: bool },
    Compose(bool),
    Optional(bool),
    Number(Number),
    Instant(bool),
    Offset,
    Formatter(bool),
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Number {
    Value,
    Fixed,
    Signed,
    Fraction,
    Text(bool),
    Lookup,
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (FormatterBuilder, "parseStrict", "()Ljava/time/format/DateTimeFormatterBuilder;") => Self::Directive(0, true),
        (FormatterBuilder, "parseLenient", "()Ljava/time/format/DateTimeFormatterBuilder;") => Self::Directive(0, false),
        (FormatterBuilder, "padNext", "(I)Ljava/time/format/DateTimeFormatterBuilder;") => Self::Directive(1, false),
        (FormatterBuilder, "padNext", "(IC)Ljava/time/format/DateTimeFormatterBuilder;") => Self::Directive(1, true),
        (FormatterBuilder, "parseDefaulting", "(Ljava/time/temporal/TemporalField;J)Ljava/time/format/DateTimeFormatterBuilder;") => Self::Directive(2, false),
        (FormatterBuilder, "appendValueReduced", "(Ljava/time/temporal/TemporalField;III)Ljava/time/format/DateTimeFormatterBuilder;") => Self::Directive(3, false),
        (FormatterBuilder, "appendValueReduced", "(Ljava/time/temporal/TemporalField;IILjava/time/chrono/ChronoLocalDate;)Ljava/time/format/DateTimeFormatterBuilder;") => Self::Directive(3, true),
        (FormatterBuilder, "appendChronologyId", "()Ljava/time/format/DateTimeFormatterBuilder;") => Self::Directive(4, false),
        (FormatterBuilder, "appendChronologyText", "(Ljava/time/format/TextStyle;)Ljava/time/format/DateTimeFormatterBuilder;") => Self::Directive(4, true),
        (FormatterBuilder, "appendOffset", "(Ljava/lang/String;Ljava/lang/String;)Ljava/time/format/DateTimeFormatterBuilder;") => Self::Directive(5, false),
        (FormatterBuilder, "appendLocalizedOffset", "(Ljava/time/format/TextStyle;)Ljava/time/format/DateTimeFormatterBuilder;") => Self::Directive(6, false),
        (FormatterBuilder, "appendZoneRegionId", "()Ljava/time/format/DateTimeFormatterBuilder;") => Self::Directive(7, false),
        (FormatterBuilder, "appendZoneId", "()Ljava/time/format/DateTimeFormatterBuilder;") => Self::Directive(8, false),
        (FormatterBuilder, "appendZoneOrOffsetId", "()Ljava/time/format/DateTimeFormatterBuilder;") => Self::Directive(14, false),
        (FormatterBuilder, "appendLocalized", "(Ljava/time/format/FormatStyle;Ljava/time/format/FormatStyle;)Ljava/time/format/DateTimeFormatterBuilder;") => Self::Directive(12, false),
        (FormatterBuilder, "appendLocalized", "(Ljava/lang/String;)Ljava/time/format/DateTimeFormatterBuilder;") => Self::Directive(13, false),
        (FormatterBuilder, "appendZoneText", "(Ljava/time/format/TextStyle;)Ljava/time/format/DateTimeFormatterBuilder;") => Self::Directive(9, false),
        (FormatterBuilder, "appendZoneText", "(Ljava/time/format/TextStyle;Ljava/util/Set;)Ljava/time/format/DateTimeFormatterBuilder;") => Self::Directive(9, true),
        (FormatterBuilder, "appendGenericZoneText", "(Ljava/time/format/TextStyle;)Ljava/time/format/DateTimeFormatterBuilder;") => Self::Directive(10, false),
        (FormatterBuilder, "appendGenericZoneText", "(Ljava/time/format/TextStyle;Ljava/util/Set;)Ljava/time/format/DateTimeFormatterBuilder;") => Self::Directive(10, true),
        (FormatterBuilder, "appendDayPeriodText", "(Ljava/time/format/TextStyle;)Ljava/time/format/DateTimeFormatterBuilder;") => Self::Directive(11, false),
        (FormatterBuilder, "getLocalizedDateTimePattern", "(Ljava/lang/String;Ljava/time/chrono/Chronology;Ljava/util/Locale;)Ljava/lang/String;") => Self::Skeleton(true),
        (Formatter, "ofLocalizedPattern", "(Ljava/lang/String;)Ljava/time/format/DateTimeFormatter;") => Self::Skeleton(false),
        (FormatterBuilder, "<init>", "()V") => Self::Init,
        (FormatterBuilder, "parseCaseInsensitive", BUILDER) => Self::Insensitive(true),
        (FormatterBuilder, "parseCaseSensitive", BUILDER) => Self::Insensitive(false),
        (FormatterBuilder, "appendPattern", PATTERN) => Self::Append { pattern: true, character: false },
        (FormatterBuilder, "appendLiteral", PATTERN | CHAR) => Self::Append { pattern: false, character: descriptor == CHAR },
        (FormatterBuilder, "append" | "appendOptional", COMPOSE) => Self::Compose(name=="appendOptional"),
        (FormatterBuilder, "optionalStart" | "optionalEnd", BUILDER) => Self::Optional(name=="optionalStart"),
        (FormatterBuilder, "appendText", "(Ljava/time/temporal/TemporalField;Ljava/util/Map;)Ljava/time/format/DateTimeFormatterBuilder;") => Self::Number(Number::Lookup),
        (FormatterBuilder, "appendText", VALUE | "(Ljava/time/temporal/TemporalField;Ljava/time/format/TextStyle;)Ljava/time/format/DateTimeFormatterBuilder;") => Self::Number(Number::Text(descriptor != VALUE)),
        (FormatterBuilder, "appendValue", "(Ljava/time/temporal/TemporalField;IILjava/time/format/SignStyle;)Ljava/time/format/DateTimeFormatterBuilder;") => Self::Number(Number::Signed),
        (FormatterBuilder, "appendValue", VALUE | FIXED) => Self::Number(if descriptor == VALUE { Number::Value } else { Number::Fixed }),
        (FormatterBuilder, "appendFraction", FRACTION) => Self::Number(Number::Fraction),
        (FormatterBuilder, "appendInstant", BUILDER | "(I)Ljava/time/format/DateTimeFormatterBuilder;") => Self::Instant(descriptor != BUILDER),
        (FormatterBuilder, "appendOffsetId", BUILDER) => Self::Offset,
        (FormatterBuilder, "toFormatter", FORMATTED | LOCALIZED) => Self::Formatter(descriptor == LOCALIZED),
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        match self {
            Self::Skeleton(pattern) => return directives::skeleton(class, pattern, linker, code),
            Self::Directive(op, extra) => return directives::emit(class,op,extra,linker,code),
            Self::Init => code.extend([
                W::LocalGet(0),
                W::RefCastNonNull(HeapType::Concrete(class)),
                W::Call(linker.import(Import::ZonedBuilderNew)),
                W::StructSet {
                    struct_type_index: class,
                    field_index: STATE,
                },
            ]),
            Self::Insensitive(insensitive) => {
                state(class, code);
                code.extend([
                    W::I32Const(i32::from(insensitive)),
                    W::Call(linker.import(Import::ZonedBuilderCase)),
                    W::LocalGet(0),
                ]);
            }
            Self::Append { pattern, character } => {
                return append(class, pattern, character, linker, code);
            }
            Self::Optional(start) => {
                optional(class, start, linker, code);
                code.push(W::LocalGet(0));
            }
            Self::Compose(optional_child) => {
                require_nonnull(1, "formatter", linker, code);
                if optional_child {
                    optional(class, true, linker, code);
                }
                state(class, code);
                let formatter = linker.builtin_instance(Formatter.builtin());
                field(formatter, super::formatters::PROGRAM, 1, code);
                field(formatter, STYLE, 1, code);
                code.push(W::I32Const(i32::from(!optional_child)));
                code.push(W::Call(linker.import(Import::ZonedBuilderCompose)));
                if optional_child {
                    optional(class, false, linker, code);
                }
                fields::record(class, 2, true, linker, code)?;
                code.push(W::LocalGet(0));
                return Ok(vec![PAYLOAD]);
            }
            Self::Number(operation) => return number(class, operation, linker, code),
            Self::Instant(explicit) => {
                state(class, code);
                let chars = linker.classes.load("[C")?;
                code.extend([
                    W::I32Const(i32::from(explicit)),
                    if explicit {
                        W::LocalGet(1)
                    } else {
                        W::I32Const(0)
                    },
                    W::ArrayNewFixed {
                        array_type_index: chars,
                        array_size: 0,
                    },
                    W::Call(linker.import(Import::ZonedBuilderInstant)),
                ]);
                append_result(1 + u32::from(explicit), chars, linker, code);
                return Ok(vec![PAYLOAD]);
            }
            Self::Offset => {
                state(class, code);
                code.extend([
                    W::Call(linker.import(Import::ZonedBuilderOffset)),
                    W::LocalGet(0),
                ]);
            }
            Self::Formatter(explicit) => return finish(class, explicit, linker, code),
        }
        Ok(vec![])
    }
}

fn optional<R: Read + Seek>(
    class: u32,
    start: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    state(class, code);
    code.extend([
        W::I32Const(i32::from(start)),
        W::Call(linker.import(Import::ZonedBuilderOptional)),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    throw_message(
        Builtin::IllegalStateException,
        concat::word(
            "Cannot call optionalEnd() as there was no previous call to optionalStart()",
            linker,
        ),
        linker,
        code,
    );
    code.push(W::End);
}

fn state(class: u32, code: &mut Vec<W<'static>>) {
    field(class, STATE, 0, code);
    code.push(W::RefAsNonNull);
}

fn append<R: Read + Seek>(
    class: u32,
    pattern: bool,
    character: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    if !character {
        require_nonnull(1, if pattern { "pattern" } else { "literal" }, linker, code);
    }
    state(class, code);
    let string = linker.runtime_string();
    let chars = linker.classes.load("[C")?;
    if character {
        code.extend([
            W::LocalGet(1),
            W::ArrayNewFixed {
                array_type_index: chars,
                array_size: 1,
            },
        ]);
    } else {
        code.extend(super::super::standard::text(1, string, chars));
    }
    code.extend([
        W::I32Const(if pattern {
            i32::from(linker.classes.target_release())
        } else {
            0
        }),
        W::Call(linker.import(Import::ZonedBuilderAppend)),
    ]);
    append_result(2, chars, linker, code);
    Ok(vec![PAYLOAD])
}

fn number<R: Read + Seek>(
    class: u32,
    operation: Number,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    require_nonnull(1, "field", linker, code);
    let chrono_field = linker.builtin_instance(Builtin::ChronoField);
    if matches!(operation, Number::Fraction) {
        code.extend([
            W::LocalGet(1),
            W::RefTestNonNull(HeapType::Concrete(chrono_field)),
            W::I32Eqz,
            W::If(BlockType::Empty),
        ]);
        custom_fraction(class, linker, code)?;
        code.extend([W::Return, W::End]);
    }
    if matches!(operation, Number::Lookup) {
        return lookup(class, chrono_field, linker, code);
    }
    // appendText(QUARTER_OF_YEAR) uses the same locale data and parsed
    // field as Q/q patterns. It does not occupy an application field slot.
    let quarter = if matches!(operation, Number::Text(_)) {
        let slot = linker.object_constant(Builtin::IsoField, "QUARTER_OF_YEAR");
        code.push(W::Call(linker.initialize(slot.owner)));
        Some(slot.index)
    } else {
        None
    };
    state(class, code);
    fields::selector(chrono_field, code);
    let error = match operation {
        Number::Lookup => unreachable!(),
        Number::Value => {
            code.extend([W::I32Const(0), W::I32Const(0), W::I32Const(0)]);
            2
        }
        Number::Text(explicit) => {
            code.extend([
                W::I32Const(abi::QUARTER_TEXT),
                W::I32Const(4),
                W::LocalGet(1),
                W::GlobalGet(quarter.expect("text selector")),
                W::RefEq,
                W::Select,
            ]);
            if explicit {
                require_nonnull(2, "textStyle", linker, code);
                field(linker.classes.load_builtin(TextStyle.builtin()), 1, 2, code);
            } else {
                code.push(W::I32Const(0));
            }
            code.push(W::I32Const(0));
            if explicit { 3 } else { 2 }
        }
        Number::Signed => {
            require_nonnull(4, "signStyle", linker, code);
            field(linker.classes.load_builtin(SignStyle.builtin()), 1, 4, code);
            code.extend([
                W::I32Const(abi::SIGNED_VALUE),
                W::I32Add,
                W::LocalGet(2),
                W::LocalGet(3),
            ]);
            5
        }
        Number::Fixed => {
            code.extend([W::I32Const(1), W::LocalGet(2), W::I32Const(0)]);
            3
        }
        Number::Fraction => {
            code.extend([
                W::LocalGet(4),
                W::I32Eqz,
                W::I32Eqz,
                W::I32Const(2),
                W::I32Add,
                W::LocalGet(2),
                W::LocalGet(3),
            ]);
            5
        }
    };
    let chars = linker.classes.load("[C")?;
    code.extend([
        W::I32Const(i32::from(linker.classes.target_release())),
        W::ArrayNewFixed {
            array_type_index: chars,
            array_size: 0,
        },
        W::Call(linker.import(Import::ZonedBuilderNumber)),
    ]);
    append_result(error, chars, linker, code);
    if let Some(slot) = quarter {
        code.extend([
            W::LocalGet(1), W::GlobalGet(slot), W::RefEq, W::I32Eqz,
            W::If(BlockType::Empty),
        ]);
    }
    fields::record(class, error, false, linker, code)?;
    if quarter.is_some() {
        code.push(W::End);
    }
    Ok(vec![PAYLOAD])
}

fn custom_fraction<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let chars = linker.classes.load("[C")?;
    let range = Builtin::ValueRange;
    code.extend([
        W::LocalGet(1),
        W::Call(virtual_call(
            Builtin::Temporal(temporal::Class::Field),
            "range",
            "()Ljava/time/temporal/ValueRange;",
            linker,
        )?),
        W::LocalTee(5),
        W::Call(virtual_call(range, "isFixed", "()Z", linker)?),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::Call(concat::word(
            "Field must have a fixed set of values: ",
            linker,
        )),
        W::LocalGet(1),
        W::Call(linker.object_to_string()?),
        W::Call(linker.concatenate_strings(2)),
        W::LocalSet(5),
    ]);
    exceptions::throw_new_with_message(
        linker.exception(Builtin::IllegalArgumentException),
        W::LocalGet(5),
        code,
    );
    code.push(W::End);
    state(class, code);
    code.extend([
        W::LocalGet(2),
        W::LocalGet(3),
        W::LocalGet(4),
        W::LocalGet(5),
        W::Call(virtual_call(range, "getMinimum", "()J", linker)?),
        W::LocalGet(5),
        W::Call(virtual_call(range, "getMaximum", "()J", linker)?),
        W::ArrayNewFixed {
            array_type_index: chars,
            array_size: 0,
        },
        W::Call(linker.import(Import::ZonedBuilderCustomFraction)),
    ]);
    append_result(5, chars, linker, code);
    fields::record(class, 5, false, linker, code)
}

// Copy entries via the guest interfaces. Do not change the builder until
// iteration has completed, since a Map implementation can throw or reenter.
fn lookup<R: Read + Seek>(
    class: u32,
    chrono_field: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    use crate::wasm::bytecode::{boxing::Primitive, collections::Class as Collection, standard};
    let (table, iter, item, key, label) = (3, 4, 5, 6, 7);
    let iterator = Builtin::Collections(Collection::Iterator);
    let entry = Builtin::Collections(Collection::MapEntry);
    let long = Builtin::Wrapper(Primitive::Long);
    let string = linker.runtime_string();
    let chars = linker.classes.load("[C")?;
    require_nonnull(2, "textLookup", linker, code);
    code.extend([
        W::Call(linker.import(Import::ZonedLookupNew)),
        W::LocalSet(table),
        W::LocalGet(2),
        W::Call(virtual_call(
            Builtin::Collections(Collection::Map),
            "entrySet",
            "()Ljava/util/Set;",
            linker,
        )?),
        W::Call(virtual_call(
            Builtin::Collections(Collection::Set),
            "iterator",
            "()Ljava/util/Iterator;",
            linker,
        )?),
        W::LocalSet(iter),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(iter),
        W::Call(virtual_call(iterator, "hasNext", "()Z", linker)?),
        W::I32Eqz,
        W::BrIf(1),
        W::LocalGet(iter),
        W::Call(virtual_call(
            iterator,
            "next",
            "()Ljava/lang/Object;",
            linker,
        )?),
        W::LocalTee(item),
        W::Call(virtual_call(
            entry,
            "getKey",
            "()Ljava/lang/Object;",
            linker,
        )?),
    ]);
    let long_class = linker.classes.load_builtin(long);
    linker.bytecode_cast(long_class, key, code);
    code.extend([
        W::Drop,
        W::LocalGet(item),
        W::Call(virtual_call(
            entry,
            "getValue",
            "()Ljava/lang/Object;",
            linker,
        )?),
    ]);
    linker.bytecode_cast(string, label, code);
    code.push(W::Drop);

    code.extend([
        W::LocalGet(table),
        W::RefAsNonNull,
        W::LocalGet(key),
        W::RefIsNull,
        W::LocalGet(key),
        W::RefIsNull,
        W::If(BlockType::Result(ValType::I64)),
        W::I64Const(0),
        W::Else,
        W::LocalGet(key),
        W::Call(virtual_call(long, "longValue", "()J", linker)?),
        W::End,
        W::LocalGet(label),
        W::RefIsNull,
        W::If(BlockType::Result(ValType::Ref(RefType::ARRAYREF))),
        W::RefNull(ARRAY_HEAP),
        W::Else,
    ]);
    code.extend(standard::text(label, string, chars));
    code.extend([
        W::End,
        W::Call(linker.import(Import::ZonedLookupPut)),
        W::Br(0),
        W::End,
        W::End,
    ]);
    state(class, code);
    fields::selector(chrono_field, code);
    code.extend([
        W::LocalGet(table),
        W::RefAsNonNull,
        W::Call(linker.import(Import::ZonedBuilderLookup)),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    if linker.classes.target_release() <= 11 {
        code.extend(exceptions::throw_new(
            linker.exception(Builtin::NullPointerException),
        ));
    } else {
        throw_message(
            Builtin::NullPointerException,
            concat::word(
                r#"Cannot invoke "String.length()" because the return value of "java.util.Map$Entry.getKey()" is null"#,
                linker,
            ),
            linker,
            code,
        );
    }
    code.extend([W::End, W::LocalGet(0)]);
    fields::record(class, label, false, linker, code)?;
    Ok(vec![
        ValType::Ref(RefType::EXTERNREF),
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
    ])
}

fn append_result<R: Read + Seek>(
    error: u32,
    chars: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let string = linker.runtime_string();
    code.extend([
        W::LocalTee(error),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(error),
        W::RefCastNonNull(HeapType::Concrete(chars)),
        W::StructNew(string),
        W::LocalSet(error),
    ]);
    code.extend(exceptions::new_throwable(
        linker.exception(Builtin::IllegalArgumentException),
        W::RefNull(NULL_REF),
        W::LocalGet(error),
        false,
    ));
    code.extend([W::Throw(TAG), W::End, W::LocalGet(0)]);
}

fn finish<R: Read + Seek>(
    class: u32,
    explicit: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let locals = if explicit {
        require_nonnull(1, "locale", linker, code);
        vec![]
    } else {
        code.extend([W::Call(linker.format_locale()), W::LocalSet(1)]);
        vec![PAYLOAD]
    };
    code.push(W::I32Const(abi::ISO_LOCAL));
    state(class, code);
    code.extend([
        W::LocalGet(1),
        W::RefCastNonNull(HeapType::Abstract {
            shared: false,
            ty: AbstractHeapType::Struct,
        }),
        W::I32Const(i32::from(linker.classes.target_release())),
        W::Call(linker.import(Import::ZonedBuilderFinish)),
        W::LocalGet(1),
        W::RefNull(NULL_REF),
        W::RefNull(NULL_REF),
    ]);
    super::formatters::push_resolver("SMART", linker, code);
    fields::snapshot(class, linker, code)?;
    decimal::standard(linker, code);
    code.push(W::RefNull(NULL_REF));
    code.extend([W::StructNew(linker.builtin_instance(Formatter.builtin()))]);
    Ok(locals)
}
