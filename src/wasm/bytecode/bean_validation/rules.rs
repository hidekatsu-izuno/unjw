//! Lower standard constraints against the declared member type.
use super::super::{Value, crypto, exceptions, language, text};
use super::index::{CURRENT, INDEX, TEMP};
use super::*;
use anyhow::Context;
use crate::java::classfile::{AnnotationValue as A, RuntimeAnnotation};

const CHARS: Builtin = Builtin::Language(language::Class::CharSequence);
const DECIMAL: Builtin = Builtin::Crypto(crypto::Class::BigDecimal);
const PATTERN: Builtin = Builtin::Text(text::Class::RegexPattern);

fn string(a: &RuntimeAnnotation, key: &str) -> Option<String> {
    match a.elements.get(key) {
        Some(A::String(s)) => Some(String::from_utf16_lossy(s)),
        _ => None,
    }
}
fn integer(a: &RuntimeAnnotation, key: &str, default: i32) -> i32 {
    match a.elements.get(key) {
        Some(A::Integer(i)) => *i,
        _ => default,
    }
}

pub(super) fn flag_names(a: &RuntimeAnnotation) -> impl Iterator<Item = &str> {
    let values = match a.elements.get("flags") {
        Some(A::Array(values)) => values.as_slice(),
        _ => &[],
    };
    values.iter().filter_map(|value| match value {
        A::Enum { name, .. } => Some(name.as_str()),
        _ => None,
    })
}

fn flags(a: &RuntimeAnnotation) -> i32 {
    flag_names(a)
        .filter_map(crate::wasm::validation_xml::mappings::pattern_flag)
        .fold(0, |mask, (_, bit)| mask | i32::from(bit))
}

// Metadata and interpolation must read the same ordered flag array. A
// null context still denotes the values from the deployment descriptor.
pub(super) fn flag_array<'a, R: Read + Seek>(
    offset: i32,
    defaults: impl Iterator<Item = &'a str>,
    context: impl Fn(&mut Linker<R>, &mut Code) -> Result<()>,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    context(l, c)?;
    c.extend([W::RefIsNull, W::If(BlockType::Result(PAYLOAD))]);
    let array = l
        .classes
        .load("[Ljakarta/validation/constraints/Pattern$Flag;")?;
    let mut count = 0;
    for name in defaults {
        let item = annotation::instances::enum_constant(
            "Ljakarta/validation/constraints/Pattern$Flag;",
            name,
            l,
            c,
        )?;
        c.push(item);
        count += 1;
    }
    c.extend([
        W::ArrayNewFixed {
            array_type_index: array,
            array_size: count,
        },
        W::Else,
    ]);
    context(l, c)?;
    c.extend([
        W::I32Const(offset),
        W::Call(descriptor_call("unjwXmlFlags", XML_FLAGS, l)?),
        W::End,
    ]);
    Ok(())
}

// Both readers take the context and slot byte offset in arguments 0 and 1.
// Only a marked regexp has a flag header immediately before its UTF-8 bytes.
fn flag_header<R: Read + Seek>(l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let read = descriptor_call("unjwXmlInteger", XML_INTEGER, l)?;
    c.extend([
        W::LocalGet(0),
        W::LocalGet(1),
        W::I32Const(4),
        W::I32Add,
        W::I32Const(0),
        W::Call(read),
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Result(ValType::I32)),
        W::LocalGet(0),
        W::LocalGet(1),
        W::I32Const(0),
        W::Call(read),
        W::Else,
        W::I32Const(0),
        W::End,
    ]);
    Ok(())
}

// Only metadata access needs a Java enum array. Preserve XML order, even
// if a flag occurs more than once, and leave the matcher on its bit mask.
pub(super) fn xml_flags<R: Read + Seek>(l: &mut Linker<R>, c: &mut Code) -> Result<Vec<ValType>> {
    let flag = Builtin::Annotation(annotation::Class::Jakarta(
        annotation::jakarta::Class::PatternFlag,
    ));
    let array = l
        .classes
        .load("[Ljakarta/validation/constraints/Pattern$Flag;")?;
    let bytes = l.classes.load("[B")?;
    let context = l.classes.load("[Ljava/lang/Object;")?;
    flag_header(l, c)?;
    c.extend([
        W::LocalTee(2),
        W::I32Eqz,
        W::If(EMPTY),
        W::I32Const(0),
        W::ArrayNewDefault(array),
        W::Return,
        W::End,
        W::LocalGet(0),
        W::LocalGet(2),
        W::I32Const(5),
        W::I32Sub,
        W::LocalTee(2),
        W::I32Const(0),
        W::Call(descriptor_call("unjwXmlInteger", XML_INTEGER, l)?),
        W::LocalTee(3),
        W::ArrayNewDefault(array),
        W::LocalSet(4),
    ]);
    crate::wasm::bytecode::enums::values(flag, l, c)?;
    c.extend([
        W::LocalSet(5),
        W::Loop(EMPTY),
        W::LocalGet(4),
        cast(array),
        W::LocalGet(3),
        W::I32Const(1),
        W::I32Sub,
        W::LocalTee(3),
        W::LocalGet(5),
        cast(array),
        W::LocalGet(0),
        cast(context),
        W::I32Const(0),
        W::ArrayGet(context),
        cast(bytes),
        W::LocalGet(2),
        W::I32Const(1),
        W::I32Sub,
        W::LocalTee(2),
        W::ArrayGetU(bytes),
        W::ArrayGet(array),
        W::ArraySet(array),
        W::LocalGet(3),
        W::BrIf(0),
        W::End,
        W::LocalGet(4),
    ]);
    Ok(vec![ValType::I32, ValType::I32, PAYLOAD, PAYLOAD])
}

// Cache by constraint within a factory, since two children can share a
// regexp and supply different flags. Arguments: context, flag offset,
// descriptor ordinal, cache field, capacity, regexp offset, fallback
// regexp and fallback mask. Negative offsets select the fixed member.
pub(super) fn xml_pattern<R: Read + Seek>(l: &mut Linker<R>, c: &mut Code) -> Result<Vec<ValType>> {
    let array = l.classes.load("[Ljava/lang/Object;")?;
    c.extend([
        W::LocalGet(0),
        cast(array),
        W::LocalGet(3),
        W::ArrayGet(array),
        W::LocalTee(9),
        W::RefIsNull,
        W::If(EMPTY),
        W::LocalGet(0),
        cast(array),
        W::LocalGet(3),
        W::LocalGet(4),
        W::ArrayNewDefault(array),
        W::LocalTee(9),
        W::ArraySet(array),
        W::Else,
        W::LocalGet(9),
        cast(array),
        W::LocalGet(2),
        W::ArrayGet(array),
        W::LocalTee(10),
        W::RefIsNull,
        W::I32Eqz,
        W::If(EMPTY),
        W::LocalGet(10),
        W::Return,
        W::End,
        W::End,
    ]);
    exceptions::open_catch(c);
    c.extend([
        W::LocalGet(9),
        cast(array),
        W::LocalGet(2),
        W::LocalGet(5),
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Result(PAYLOAD)),
        W::LocalGet(6),
        W::Else,
        W::LocalGet(0),
        W::LocalGet(5),
        W::RefNull(NULL_REF),
        W::Call(descriptor_call("unjwXmlText", XML_TEXT, l)?),
        W::End,
        W::LocalGet(1),
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Result(ValType::I32)),
        W::LocalGet(7),
        W::Else,
    ]);
    flag_header(l, c)?;
    let bytes = l.classes.load("[B")?;
    c.extend([
        W::LocalTee(8),
        W::If(BlockType::Result(ValType::I32)),
        W::LocalGet(0),
        cast(array),
        W::I32Const(0),
        W::ArrayGet(array),
        cast(bytes),
        W::LocalGet(8),
        W::I32Const(1),
        W::I32Sub,
        W::ArrayGetU(bytes),
        W::Else,
        W::I32Const(0),
        W::End,
        W::End,
        W::Call(static_call(
            0,
            PATTERN,
            "compile",
            "(Ljava/lang/String;I)Ljava/util/regex/Pattern;",
            l,
        )?),
        W::LocalTee(10),
        W::ArraySet(array),
        W::LocalGet(10),
        W::Return,
    ]);
    exceptions::close_catch(c);
    c.push(W::LocalTee(10));
    let syntax = l.classes.load("java/util/regex/PatternSyntaxException")?;
    l.type_test(syntax, c);
    c.extend([
        W::I32Eqz,
        W::If(EMPTY),
        W::LocalGet(10),
        W::Throw(exceptions::TAG),
        W::End,
    ]);
    c.extend(exceptions::new_throwable(
        l.exception(ERROR),
        W::LocalGet(10),
        W::Call(concat::word("Invalid regular expression in constraint", l)),
        true,
    ));
    c.push(W::Throw(exceptions::TAG));
    Ok(vec![ValType::I32, PAYLOAD, PAYLOAD])
}

fn pattern<R: Read + Seek>(
    input: u32,
    flags: i32,
    regexp: &str,
    binding: Option<(&index::Rule, &custom::Registry)>,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let dynamic = binding.filter(|(rule, _)| rule.bound_offset.is_some());
    if let Some((rule, registry)) = dynamic {
        let (slot, count) = registry
            .pattern_slot(rule)
            .context("missing XML pattern descriptor")?;
        let expression = rule.limit_offset("regexp");
        let options = rule.limit_offset("flags");
        index::descriptor_context(B(Engine), l, c)?;
        c.extend([
            W::LocalTee(TEMP),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Result(PAYLOAD)),
            W::LocalGet(TEMP),
            W::I32Const(options.unwrap_or(-1)),
            W::I32Const(slot),
            W::I32Const(if registry.executable { 4 } else { 3 }),
            W::I32Const(count),
            W::I32Const(expression.unwrap_or(-1)),
            if expression.is_none() {
                W::Call(concat::word(regexp, l))
            } else {
                W::RefNull(NULL_REF)
            },
            W::I32Const(flags),
            W::Call(descriptor_call("unjwXmlPattern", XML_PATTERN, l)?),
            W::Else,
        ]);
    }
    let class = l.classes.load_builtin(PATTERN);
    let cache = l.global(Value::Ref(class));
    c.extend([
        W::GlobalGet(cache),
        W::RefIsNull,
        W::If(EMPTY),
        W::Call(concat::word(regexp, l)),
        W::I32Const(flags),
        W::Call(static_call(
            0,
            PATTERN,
            "compile",
            "(Ljava/lang/String;I)Ljava/util/regex/Pattern;",
            l,
        )?),
        W::GlobalSet(cache),
        W::End,
        W::GlobalGet(cache),
    ]);
    if dynamic.is_some() {
        c.push(W::End);
    }
    c.extend([
        W::LocalGet(input),
        W::Call(virtual_call(
            PATTERN,
            "matcher",
            "(Ljava/lang/CharSequence;)Ljava/util/regex/Matcher;",
            l,
        )?),
        W::Call(virtual_call(
            Builtin::Text(text::Class::RegexMatcher),
            "matches",
            "()Z",
            l,
        )?),
    ]);
    Ok(())
}

fn decimal<R: Read + Seek>(value: Option<&str>, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let (class, init) = collections::constructor(0, DECIMAL, "(Ljava/lang/String;)V", l)?;
    c.extend([W::StructNewDefault(class), W::LocalTee(TEMP)]);
    if let Some(s) = value {
        c.push(W::Call(concat::word(s, l)));
    } else {
        c.extend([
            W::LocalGet(CURRENT),
            W::Call(virtual_call(Builtin::Object, "toString", STRING, l)?),
        ]);
    }
    c.extend([W::Call(init), W::LocalGet(TEMP)]);
    Ok(())
}

// A malformed declaration is a configuration error. Keep its conversion
// separate from the handler that reports bad user input as a violation.
pub(super) fn decimal_limit<R: Read + Seek>(
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let (class, init) = collections::constructor(0, DECIMAL, "(Ljava/lang/String;)V", l)?;
    exceptions::open_catch(c);
    c.extend([
        W::StructNewDefault(class),
        W::LocalTee(1),
        W::LocalGet(0),
        W::Call(init),
        W::LocalGet(1),
        W::Return,
    ]);
    exceptions::close_catch(c);
    c.push(W::LocalTee(1));
    let number_format = l.classes.load_builtin(Builtin::NumberFormatException);
    l.type_test(number_format, c);
    c.extend([
        W::I32Eqz,
        W::If(EMPTY),
        W::LocalGet(1),
        W::Throw(exceptions::TAG),
        W::End,
    ]);
    c.extend(exceptions::new_throwable(
        l.exception(ERROR),
        W::LocalGet(1),
        W::Call(concat::word("Invalid decimal constraint limit", l)),
        true,
    ));
    c.push(W::Throw(exceptions::TAG));
    Ok(vec![PAYLOAD])
}

fn temporal_type<R: Read + Seek>(ty: &str, class: u32, l: &Linker<R>) -> Option<Builtin> {
    match ty {
        "Ljava/time/Instant;"
        | "Ljava/time/LocalDate;"
        | "Ljava/time/LocalDateTime;"
        | "Ljava/time/LocalTime;"
        | "Ljava/time/MonthDay;"
        | "Ljava/time/OffsetDateTime;"
        | "Ljava/time/OffsetTime;"
        | "Ljava/time/Year;"
        | "Ljava/time/YearMonth;"
        | "Ljava/time/ZonedDateTime;" => l.classes.builtin(class).filter(|b| {
            b.method("now", &format!("(){ty}")).is_some()
                && b.method("compareTo", "(Ljava/lang/Object;)I").is_some()
        }),
        _ => None,
    }
}

// Only XML extensions need the formal target types of built-in validators.
// Compare declared types at link time without loading provider-specific classes.
pub(super) fn default_targets<R: Read + Seek>(
    rule: &RuntimeAnnotation,
    actual: u32,
    l: &mut Linker<R>,
) -> Result<Vec<u32>> {
    use crate::wasm::bytecode::arrays::Component;
    let mut targets = Vec::new();
    let mut add = |ty| {
        let id = l.classes.load_builtin(ty);
        if l.classes.is_assignable(actual, id) {
            targets.push(id);
        }
    };
    let kind = rule
        .descriptor
        .rsplit('/')
        .next()
        .unwrap()
        .trim_end_matches(';');
    match kind {
        "Null" | "NotNull" => add(Builtin::Object),
        "AssertTrue" | "AssertFalse" => add(Builtin::Wrapper(Primitive::Boolean)),
        "NotBlank" | "Pattern" | "Email" => add(CHARS),
        "Size" | "NotEmpty" => {
            add(CHARS);
            add(J(C::Collection));
            add(J(C::Map));
            match l.classes.component(actual) {
                Some(Component::Reference(_)) => {
                    targets.push(l.classes.load("[Ljava/lang/Object;")?)
                }
                Some(Component::Primitive(_)) => targets.push(actual),
                None => {}
            }
        }
        "Digits" | "Positive" | "PositiveOrZero" | "Negative" | "NegativeOrZero" | "Min"
        | "Max" | "DecimalMin" | "DecimalMax" => {
            add(CHARS);
            add(Builtin::Number);
            if kind != "Digits" {
                // Number also has more specific implementations for these types.
                for p in [
                    Primitive::Byte,
                    Primitive::Short,
                    Primitive::Int,
                    Primitive::Long,
                    Primitive::Float,
                    Primitive::Double,
                ] {
                    add(Builtin::Wrapper(p));
                }
                add(DECIMAL);
                add(Builtin::Crypto(crypto::Class::BigInteger));
            }
        }
        "Future" | "FutureOrPresent" | "Past" | "PastOrPresent" => {
            add(Builtin::Date);
            add(Builtin::Calendar(super::super::calendar::Class::Calendar));
            let ty = format!("L{};", l.classes.name(actual));
            if temporal_type(&ty, actual, l).is_some() {
                targets.push(actual);
            }
        }
        _ => {}
    }
    Ok(targets)
}

fn emit_limit<R: Read + Seek>(
    a: &index::Rule,
    key: &str,
    default: i32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    if let Some(offset) = a.limit_offset(key) {
        index::descriptor_context(B(Engine), l, c)?;
        index::integer_value(offset, default, l, c)?;
    } else {
        c.push(W::I32Const(default));
    }
    Ok(())
}

pub(super) fn emit<R: Read + Seek>(
    a: &index::Rule,
    ty: &str,
    registry: &custom::Registry,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<(String, messages::Text)> {
    let Parameters {
        kind,
        template,
        min,
        max,
        regexp,
        value,
        bound,
        inclusive,
        ..
    } = parameters(a);
    let class = if let Some(p) = Primitive::of(ty.as_bytes()[0]) {
        l.classes.load_builtin(Builtin::Wrapper(p))
    } else {
        l.classes.load(
            ty.strip_prefix('L')
                .and_then(|s| s.strip_suffix(';'))
                .unwrap_or(ty),
        )?
    };
    let temporal = temporal_type(ty, class, l);
    let calendar = Builtin::Calendar(super::super::calendar::Class::Calendar);
    let mut accepts = |b| {
        let target = l.classes.load_builtin(b);
        l.classes.is_assignable(class, target)
    };
    let size = match kind {
        "NotEmpty" | "Size" if !ty.starts_with('[') => [CHARS, J(C::Collection), J(C::Map)]
            .into_iter()
            .find(|&b| accepts(b)),
        _ => None,
    };
    let numeric_text = matches!(
        kind,
        "Positive"
            | "PositiveOrZero"
            | "Negative"
            | "NegativeOrZero"
            | "Min"
            | "Max"
            | "DecimalMin"
            | "DecimalMax"
            | "Digits"
    ) && accepts(CHARS);
    let supported = match kind {
        "Null" | "NotNull" => true,
        "Future" | "FutureOrPresent" | "Past" | "PastOrPresent" => {
            temporal.is_some() || accepts(Builtin::Date) || accepts(calendar)
        }
        "AssertTrue" | "AssertFalse" => accepts(Builtin::Wrapper(Primitive::Boolean)),
        "Size" | "NotEmpty" => ty.starts_with('[') || size.is_some(),
        "NotBlank" | "Pattern" | "Email" => accepts(CHARS),
        "Positive" | "PositiveOrZero" | "Negative" | "NegativeOrZero" | "Min" | "Max"
        | "DecimalMin" | "DecimalMax" | "Digits" => numeric_text || accepts(Builtin::Number),
        _ => false,
    };
    let date = matches!(
        kind,
        "Future" | "FutureOrPresent" | "Past" | "PastOrPresent"
    ) && accepts(Builtin::Date);
    if !supported {
        throw(B(UnexpectedType), l, c);
        return Ok((template, messages::Text::default()));
    }
    if a.custom_offsets.is_some() && matches!(kind, "Size" | "Digits") {
        // A parent constraint can supply arbitrary ints. Check the final
        // range, including defaults, before accepting even a null value.
        if kind == "Size" {
            emit_limit(a, "min", min, l, c)?;
            c.extend([
                W::LocalTee(INDEX),
                W::I32Const(0),
                W::I32LtS,
                W::LocalGet(INDEX),
            ]);
            emit_limit(a, "max", max, l, c)?;
            c.push(W::I32GtS);
        } else {
            for key in ["integer", "fraction"] {
                emit_limit(a, key, integer(a, key, 0), l, c)?;
                c.extend([W::I32Const(0), W::I32LtS]);
            }
        }
        c.extend([W::I32Or, W::If(EMPTY)]);
        throw(ERROR, l, c);
        c.push(W::End);
    }
    c.extend([
        W::LocalGet(CURRENT),
        W::RefIsNull,
        W::If(BlockType::Result(ValType::I32)),
        W::I32Const(i32::from(!matches!(
            kind,
            "NotNull" | "NotBlank" | "NotEmpty"
        ))),
        W::Else,
    ]);
    // A validator is selected using the declared type, but its erased
    // bridge casts the supplied object to the validator's actual input type.
    // Null checks accept any object. Wrong values for a supported constraint
    // fail during validation, independently of constraint selection.
    let input = match kind {
        "Null" | "NotNull" => None,
        "Digits" if !numeric_text => Some(l.classes.load_builtin(Builtin::Number)),
        "Digits" | "NotBlank" | "Pattern" | "Email" => Some(l.classes.load_builtin(CHARS)),
        "Size" | "NotEmpty" if size.is_some() => Some(l.classes.load_builtin(size.unwrap())),
        _ if numeric_text => Some(l.classes.load_builtin(CHARS)),
        _ => Some(class),
    };
    if let Some(input) = input {
        c.push(W::LocalGet(CURRENT));
        l.type_test(input, c);
        c.extend([W::I32Eqz, W::If(EMPTY)]);
        let cast_error = l.exception(Builtin::ClassCastException);
        c.extend(exceptions::new_throwable(
            l.exception(ERROR),
            W::StructNewDefault(cast_error),
            W::RefNull(NULL_REF),
            true,
        ));
        c.extend([W::Throw(exceptions::TAG), W::End]);
    }
    // Parse the input independently of the annotation bound. Only malformed
    // input is a constraint violation. Other exceptions must propagate.
    if numeric_text {
        c.extend([W::Block(BlockType::Result(ValType::I32)), W::Block(EMPTY)]);
        exceptions::open_catch(c);
        decimal(None, l, c)?;
        c.extend([W::Drop, W::Br(2)]);
        exceptions::close_catch(c);
        c.push(W::LocalTee(TEMP));
        let number_format = l.classes.load_builtin(Builtin::NumberFormatException);
        l.type_test(number_format, c);
        c.extend([
            W::I32Eqz,
            W::If(EMPTY),
            W::LocalGet(TEMP),
            W::Throw(exceptions::TAG),
            W::End,
            W::I32Const(0),
            W::Br(1),
            W::End,
        ]);
        c.push(W::LocalGet(TEMP));
    }
    match kind {
        "Future" | "FutureOrPresent" | "Past" | "PastOrPresent" => {
            // Select the API at link time, but read the clock on every validation.
            c.push(W::LocalGet(CURRENT));
            if let Some(b) = temporal {
                clock(l, c)?;
                c.extend([
                    W::Call(static_call(
                        0,
                        b,
                        "now",
                        &format!("(Ljava/time/Clock;){ty}"),
                        l,
                    )?),
                    W::Call(virtual_call(b, "compareTo", "(Ljava/lang/Object;)I", l)?),
                    W::I32Const(0),
                    match kind {
                        "Future" => W::I32GtS,
                        "FutureOrPresent" => W::I32GeS,
                        "Past" => W::I32LtS,
                        _ => W::I32LeS,
                    },
                ]);
            } else {
                let (b, name) = if date {
                    (Builtin::Date, "getTime")
                } else {
                    (calendar, "getTimeInMillis")
                };
                c.push(W::Call(virtual_call(b, name, "()J", l)?));
                clock(l, c)?;
                c.extend([
                    W::Call(virtual_call(
                        Builtin::by_name("java/time/Clock").unwrap(),
                        "millis",
                        "()J",
                        l,
                    )?),
                    match kind {
                        "Future" => W::I64GtS,
                        "FutureOrPresent" => W::I64GeS,
                        "Past" => W::I64LtS,
                        _ => W::I64LeS,
                    },
                ]);
            }
        }
        "Null" | "NotNull" => {
            c.push(W::I32Const(i32::from(kind == "NotNull")));
        }
        "AssertTrue" | "AssertFalse" => {
            c.extend([
                W::LocalGet(CURRENT),
                W::Call(virtual_call(
                    Builtin::Wrapper(Primitive::Boolean),
                    "booleanValue",
                    "()Z",
                    l,
                )?),
            ]);
            if kind == "AssertFalse" {
                c.push(W::I32Eqz);
            }
        }
        "NotBlank" => {
            c.extend([
                W::LocalGet(CURRENT),
                W::Call(virtual_call(Builtin::Object, "toString", STRING, l)?),
                W::Call(virtual_call(Builtin::String, "isBlank", "()Z", l)?),
                W::I32Eqz,
            ]);
        }
        "Size" | "NotEmpty" => {
            c.push(W::LocalGet(CURRENT));
            if let Some(b) = size {
                c.push(W::Call(virtual_call(
                    b,
                    if b == CHARS { "length" } else { "size" },
                    "()I",
                    l,
                )?));
            } else {
                c.extend([cast(class), W::ArrayLen]);
            }
            if kind == "NotEmpty" {
                c.extend([W::I32Const(0), W::I32GtS]);
            } else {
                c.push(W::LocalTee(INDEX));
                emit_limit(a, "min", min, l, c)?;
                c.extend([W::I32GeS, W::LocalGet(INDEX)]);
                emit_limit(a, "max", max, l, c)?;
                c.extend([W::I32LeS, W::I32And]);
            }
        }
        "Email" => {
            c.extend([
                W::LocalGet(CURRENT),
                W::Call(virtual_call(Builtin::Object, "toString", STRING, l)?),
                W::Call(static_call(
                    l.builtin_instance(B(Engine)),
                    B(Engine),
                    "unjwEmail",
                    EMAIL,
                    l,
                )?),
            ]);
            if a.bound_offset.is_some() || regexp != ".*" || flags(a) != 0 {
                c.push(W::If(BlockType::Result(ValType::I32)));
                pattern(CURRENT, flags(a), &regexp, Some((a, registry)), l, c)?;
                c.extend([W::Else, W::I32Const(0), W::End]);
            }
        }
        "Pattern" => {
            pattern(CURRENT, flags(a), &regexp, Some((a, registry)), l, c)?;
        }
        "Digits" => {
            if !numeric_text {
                decimal(None, l, c)?;
            }
            c.extend([
                W::Call(virtual_call(DECIMAL, "precision", "()I", l)?),
                W::LocalGet(TEMP),
                W::Call(virtual_call(DECIMAL, "scale", "()I", l)?),
                W::LocalTee(INDEX),
                W::I32Sub,
            ]);
            emit_limit(a, "integer", integer(a, "integer", 0), l, c)?;
            c.extend([W::I32LeS, W::LocalGet(INDEX)]);
            emit_limit(a, "fraction", integer(a, "fraction", 0), l, c)?;
            c.extend([W::I32LeS, W::I32And]);
        }
        _ => {
            let op = match kind {
                "Positive" => 0,
                "PositiveOrZero" => 1,
                "Negative" => 2,
                "NegativeOrZero" => 3,
                "DecimalMin" if !inclusive => 0,
                "DecimalMax" if !inclusive => 2,
                "Min" | "DecimalMin" => 1,
                _ => 3,
            };
            let dynamic = |offset, l: &mut Linker<R>, c: &mut Code| {
                index::long_value(offset, value, l, c, |l, c| {
                    index::descriptor_context(B(Engine), l, c)
                })
            };
            if numeric_text
                || kind.starts_with("Decimal")
                || matches!(ty, "Ljava/math/BigDecimal;" | "Ljava/math/BigInteger;")
            {
                if !numeric_text {
                    decimal(None, l, c)?;
                }
                if kind.starts_with("Decimal") {
                    if let Some(offset) = a.limit_offset("value") {
                        index::descriptor_context(B(Engine), l, c)?;
                        index::text_value(offset, &bound, l, c)?;
                    } else {
                        c.push(W::Call(concat::word(&bound, l)));
                    }
                    c.push(W::Call(descriptor_call(
                        "unjwDecimalLimit",
                        DECIMAL_LIMIT,
                        l,
                    )?));
                } else if let Some(offset) = a.limit_offset("value") {
                    dynamic(offset, l, c)?;
                    c.push(W::Call(static_call(
                        0,
                        DECIMAL,
                        "valueOf",
                        "(J)Ljava/math/BigDecimal;",
                        l,
                    )?));
                } else {
                    decimal(Some(&bound), l, c)?;
                }
                c.push(W::Call(virtual_call(
                    DECIMAL,
                    "compareTo",
                    "(Ljava/math/BigDecimal;)I",
                    l,
                )?));
                if let Some(offset) = a
                    .limit_offset("inclusive")
                    .filter(|_| kind.starts_with("Decimal"))
                {
                    // For an integral comparison result, cmp > -inclusive
                    // and cmp < inclusive also cover equality without a branch.
                    let minimum = kind == "DecimalMin";
                    if minimum {
                        c.push(W::I32Const(0));
                    }
                    index::descriptor_context(B(Engine), l, c)?;
                    if a.custom_offsets.is_some() {
                        index::integer_value(offset, i32::from(inclusive), l, c)?;
                    } else {
                        index::inclusive_value(offset, inclusive, l, c)?;
                    }
                    if minimum {
                        c.extend([W::I32Sub, W::I32GtS]);
                    } else {
                        c.push(W::I32LtS);
                    }
                } else {
                    c.extend([
                        W::I32Const(0),
                        [W::I32GtS, W::I32GeS, W::I32LtS, W::I32LeS][op].clone(),
                    ]);
                }
            } else if matches!(ty, "D" | "F" | "Ljava/lang/Double;" | "Ljava/lang/Float;") {
                c.extend([
                    W::LocalGet(CURRENT),
                    W::Call(virtual_call(Builtin::Number, "doubleValue", "()D", l)?),
                ]);
                if let Some(offset) = a.limit_offset("value") {
                    dynamic(offset, l, c)?;
                    c.push(W::F64ConvertI64S);
                } else {
                    c.push(W::F64Const((value as f64).into()));
                }
                c.push([W::F64Gt, W::F64Ge, W::F64Lt, W::F64Le][op].clone());
            } else {
                c.extend([
                    W::LocalGet(CURRENT),
                    W::Call(virtual_call(Builtin::Number, "longValue", "()J", l)?),
                ]);
                if let Some(offset) = a.limit_offset("value") {
                    dynamic(offset, l, c)?;
                } else {
                    c.push(W::I64Const(value));
                }
                c.push([W::I64GtS, W::I64GeS, W::I64LtS, W::I64LeS][op].clone());
            }
        }
    };
    if numeric_text {
        c.push(W::End);
    }
    c.push(W::End);
    Ok(render(
        a,
        ty,
        &registry.messages,
        false,
        Parameters {
            kind,
            template,
            min,
            max,
            regexp,
            value,
            bound,
            inclusive,
        },
    ))
}

struct Parameters<'a> {
    kind: &'a str,
    template: String,
    min: i32,
    max: i32,
    regexp: String,
    value: i64,
    bound: String,
    inclusive: bool,
}
fn parameters(a: &RuntimeAnnotation) -> Parameters<'_> {
    let kind = a
        .descriptor
        .rsplit('/')
        .next()
        .unwrap()
        .trim_end_matches(';');
    let key = format!("{{jakarta.validation.constraints.{kind}.message}}");
    let template = string(a, "message").unwrap_or_else(|| key.clone());
    let min = integer(a, "min", 0);
    let max = integer(a, "max", i32::MAX);
    let regexp = string(a, "regexp").unwrap_or_else(|| ".*".into());
    let value = match a.elements.get("value") {
        Some(A::Long(x)) => *x,
        _ => 0,
    };
    let bound = string(a, "value").unwrap_or_else(|| value.to_string());
    let inclusive = !matches!(a.elements.get("inclusive"), Some(A::Boolean(false)));
    Parameters {
        kind,
        template,
        min,
        max,
        regexp,
        value,
        bound,
        inclusive,
    }
}

pub(super) fn message(
    a: &index::Rule,
    ty: &str,
    bundle: &messages::Messages,
    delegated: bool,
) -> (String, messages::Text) {
    // Only a call through MessageInterpolator has a MessageContext in
    // argument 2. Direct violations read XML bounds from the engine.
    render(a, ty, bundle, delegated, parameters(a))
}

pub(super) fn message_template(a: &RuntimeAnnotation) -> String {
    parameters(a).template
}

pub(super) fn message_attributes(a: &RuntimeAnnotation) -> Vec<(&'static str, String)> {
    attributes(a, parameters(a)).1
}

fn attributes(
    a: &RuntimeAnnotation,
    params: Parameters<'_>,
) -> (String, Vec<(&'static str, String)>) {
    let Parameters {
        kind,
        min,
        max,
        regexp,
        bound,
        inclusive,
        ..
    } = params;
    let attributes = match kind {
        "Size" => vec![("min", min.to_string()), ("max", max.to_string())],
        "Min" | "Max" => vec![("value", bound)],
        "DecimalMin" | "DecimalMax" => vec![("value", bound), ("inclusive", inclusive.to_string())],
        "Digits" => vec![
            ("integer", integer(a, "integer", 0).to_string()),
            ("fraction", integer(a, "fraction", 0).to_string()),
        ],
        "Pattern" | "Email" => vec![
            ("regexp", regexp),
            (
                "flags",
                format!("[{}]", flag_names(a).collect::<Vec<_>>().join(", ")),
            ),
        ],
        _ => Vec::new(),
    };
    (params.template, attributes)
}

fn render(
    a: &index::Rule,
    ty: &str,
    bundle: &messages::Messages,
    delegated: bool,
    params: Parameters<'_>,
) -> (String, messages::Text) {
    let kind = params.kind;
    let inclusive = params.inclusive;
    let (template, attributes) = attributes(a, params);
    let key = format!("{{jakarta.validation.constraints.{kind}.message}}");
    let default = match kind {
        "Future" => "must be a future date",
        "FutureOrPresent" => "must be a date in the present or in the future",
        "Past" => "must be a past date",
        "PastOrPresent" => "must be a date in the past or in the present",
        "NotNull" => "must not be null",
        "Null" => "must be null",
        "AssertTrue" => "must be true",
        "AssertFalse" => "must be false",
        "NotBlank" => "must not be blank",
        "NotEmpty" => "must not be empty",
        "Size" => "size must be between {min} and {max}",
        "Email" => "must be a well-formed email address",
        "Pattern" => r#"must match "{regexp}""#,
        "Digits" => "numeric value out of bounds (<{integer} digits>.<{fraction} digits> expected)",
        "Positive" => "must be greater than 0",
        "PositiveOrZero" => "must be greater than or equal to 0",
        "Negative" => "must be less than 0",
        "NegativeOrZero" => "must be less than or equal to 0",
        "DecimalMin" if a.bound_offset.is_some() => {
            "must be greater than ${inclusive ? 'or equal to ' : ''}{value}"
        }
        "DecimalMax" if a.bound_offset.is_some() => {
            "must be less than ${inclusive ? 'or equal to ' : ''}{value}"
        }
        "DecimalMin" if !inclusive => "must be greater than {value}",
        "DecimalMax" if !inclusive => "must be less than {value}",
        "Min" | "DecimalMin" => "must be greater than or equal to {value}",
        _ => "must be less than or equal to {value}",
    };
    let message = bundle.resolve(&template, |resolved| {
        let text = if resolved == key { default } else { &resolved };
        messages::Template::compile(
            text,
            &attributes,
            ty,
            a,
            a.bound_offset.map(|offset| (offset, delegated)),
        )
    });
    (template, message)
}

pub(super) const EMAIL: &str = "(Ljava/lang/String;)Z";

// Each @Email site can have its own supplementary pattern. Share the base
// address pattern, its lazy cache and IDN exception handling across all sites.
pub(super) fn email<R: Read + Seek>(l: &mut Linker<R>, c: &mut Code) -> Result<Vec<ValType>> {
    let length = virtual_call(Builtin::String, "length", "()I", l)?;
    c.extend([
        W::LocalGet(0),
        W::Call(length),
        W::I32Eqz,
        W::If(EMPTY),
        W::I32Const(1),
        W::Return,
        W::End,
        // Java counts UTF-16 code units in the local part.
        W::LocalGet(0),
        W::I32Const(64),
        W::Call(virtual_call(Builtin::String, "lastIndexOf", "(I)I", l)?),
        W::LocalTee(1),
        W::I32Const(64),
        W::I32GtU,
        W::If(EMPTY),
        W::I32Const(0),
        W::Return,
        W::End,
    ]);
    let atom = r##"(?:[a-zA-Z0-9!#$%&'*+/=?^_`{|}~\u0080-\uFFFF-]+|"(?:[^"\\\r\n]|\\.)*")"##;
    let edge = r"[a-zA-Z0-9!#$%&'*+/=?^_`{|}~\u0080-\uFFFF]";
    let label = format!(r"{edge}(?:(?:{edge}|-)*{edge})?");
    // The reference provider checks the syntax of dotted address literals
    // without requiring each decimal component to fit into an octet.
    let v4 = r"(?:[0-9]{1,3}\.){3}[0-9]{1,3}";
    let h = "[a-fA-F0-9]{1,4}";
    let mut forms = vec![format!("(?:{h}:){{7}}{h}"), format!("(?:{h}:){{6}}{v4}")];
    // A single :: replaces at least one of the eight groups. An embedded
    // dotted suffix occupies the last two groups.
    for left in 0usize..=7 {
        let before = if left == 0 {
            String::new()
        } else {
            format!("(?:{h}:){{{}}}{h}", left - 1)
        };
        let right = 7 - left;
        if right == 0 {
            forms.push(format!("{before}::"));
        } else {
            forms.push(format!("{before}::(?:{h}(?::{h}){{0,{}}})?", right - 1));
        }
        if right >= 2 {
            forms.push(format!("{before}::(?:{h}:){{0,{}}}{v4}", right - 2));
        }
    }
    let v6 = format!(r"[iI][pP][vV]6:(?:{})(?:%[a-zA-Z0-9]+)?", forms.join("|"));
    let address = format!(r"{atom}(?:\.{atom})*@(?:{label}(?:\.{label})*|\[(?:{v4}|{v6})\])");
    pattern(0, 0, &address, None, l, c)?;
    c.extend([W::I32Eqz, W::If(EMPTY), W::I32Const(0), W::Return, W::End]);
    exceptions::open_catch(c);
    c.extend([
        W::LocalGet(0),
        W::LocalGet(1),
        W::I32Const(1),
        W::I32Add,
        W::Call(virtual_call(
            Builtin::String,
            "substring",
            "(I)Ljava/lang/String;",
            l,
        )?),
        W::Call(static_call(
            0,
            Builtin::by_name("java/net/IDN").unwrap(),
            "toASCII",
            "(Ljava/lang/String;)Ljava/lang/String;",
            l,
        )?),
        W::Call(length),
        W::I32Const(255),
        W::I32LeU,
        W::Return,
    ]);
    exceptions::close_catch(c);
    c.push(W::LocalTee(2));
    let invalid = l.classes.load_builtin(ILLEGAL);
    l.type_test(invalid, c);
    c.extend([
        W::I32Eqz,
        W::If(EMPTY),
        W::LocalGet(2),
        W::Throw(exceptions::TAG),
        W::End,
        W::I32Const(0),
    ]);
    Ok(vec![ValType::I32, PAYLOAD])
}

// Keep the provider on the validator snapshot. The clock can change between
// calls, even if the validator and constraint declarations are reused.
fn clock<R: Read + Seek>(l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let engine = l.builtin_instance(B(Engine));
    field(engine, 2, 0, c);
    c.extend([
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        W::Call(static_call(
            0,
            Builtin::by_name("java/time/Clock").unwrap(),
            "systemDefaultZone",
            "()Ljava/time/Clock;",
            l,
        )?),
        W::Else,
    ]);
    field(engine, 2, 0, c);
    c.extend([
        W::Call(virtual_call(
            Builtin::by_name("jakarta/validation/ClockProvider").unwrap(),
            "getClock",
            "()Ljava/time/Clock;",
            l,
        )?),
        W::End,
    ]);
    Ok(())
}
