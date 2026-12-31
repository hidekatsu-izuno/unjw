//! Resolve application fields in the guest, where field identity, equality
//! and TemporalField.resolve implementations are available.
use super::*;
use crate::wasm::bytecode::{
    boxing::Primitive,
    collections::{self, Class as Collection},
};
const MAP: Builtin = Builtin::Collections(Collection::HashMap);
const LIST: Builtin = Builtin::Collections(Collection::ArrayList);
const BOXED: Builtin = Builtin::Wrapper(Primitive::Long);
const GET: &str = "(Ljava/lang/Object;)Ljava/lang/Object;";
use crate::wasm::bytecode::Code;

pub(super) fn read<R: Read + Seek>(
    class: u32,
    supports: bool,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    c.push(W::Block(BlockType::Empty));
    field(class, 2, 0, c);
    c.extend([W::RefIsNull, W::BrIf(0)]);
    field(class, 2, 0, c);
    c.extend([
        W::LocalGet(1),
        W::Call(virtual_call(MAP, "get", GET, l)?),
        W::RefIsNull,
        W::BrIf(0),
    ]);
    if supports {
        c.push(W::I32Const(1));
    } else {
        field(class, 2, 0, c);
        c.extend([
            W::LocalGet(1),
            W::Call(virtual_call(MAP, "get", GET, l)?),
            W::Call(virtual_call(BOXED, "longValue", "()J", l)?),
        ]);
    }
    c.extend([W::Return, W::End]);
    Ok(())
}

pub(super) fn calendar_slot(text: u32) -> u32 {
    text + 14
}

pub(super) fn week_slot(text: u32) -> u32 {
    text + 16
}

pub(super) fn resolve<R: Read + Seek>(
    class: u32,
    parsed: u32,
    text: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    // The main parser no longer needs the zone string, error index, message
    // or cause locals. Its original handle stays available for input slots.
    let (handle, result, i, key, temp) = (text + 1, text + 2, text + 3, text + 4, text + 5);
    let (list, map, value, start, other) = (text + 6, text + 7, text + 8, text + 9, text + 10);
    let (buffer, constants, changes) = (text + 11, text + 12, text + 13);
    let calendar = calendar_slot(text);
    let initial_day = text + 15;
    let week_slot = week_slot(text);
    let application = [
        W::LocalGet(calendar),
        W::I32Const(abi::pattern::APPLICATION),
        W::I32Eq,
    ];
    let (ty, init) = collections::constructor(class, MAP, "()V", l)?;
    let get = virtual_call(MAP, "get", GET, l)?;
    let unbox = virtual_call(BOXED, "longValue", "()J", l)?;
    let release = i32::from(l.classes.target_release());
    let begin = [
        W::I32Const(0),
        W::LocalSet(i),
        W::Block(BlockType::Empty),
        W::LocalGet(list),
        W::RefIsNull,
        W::BrIf(0),
        W::Loop(BlockType::Empty),
        W::LocalGet(i),
        W::LocalGet(list),
        W::Call(virtual_call(LIST, "size", "()I", l)?),
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(list),
        W::LocalGet(i),
        W::Call(virtual_call(LIST, "get", "(I)Ljava/lang/Object;", l)?),
        W::LocalSet(key),
        W::LocalGet(i),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(i),
    ];
    let end = [W::Br(0), W::End, W::End];
    c.extend([W::LocalSet(result), W::Block(BlockType::Empty)]);
    field(class, fields::FORMAT_FIELDS, 0, c);
    c.extend([W::LocalTee(list), W::RefIsNull]);
    c.extend(application.clone());
    c.extend([
        W::I32Eqz,
        W::I32And,
        W::BrIf(0),
        W::StructNewDefault(ty),
        W::LocalTee(map),
        W::Call(init),
        W::LocalGet(result),
        cast(parsed),
        W::LocalGet(map),
        W::StructSet {
            struct_type_index: parsed,
            field_index: 2,
        },
    ]);
    // Save the parse status before the index local becomes a loop counter.
    c.extend([
        W::LocalGet(i),
        W::I32Const(abi::pattern::PROVIDER_WEEKS),
        W::I32Eq,
        W::LocalSet(week_slot),
    ]);
    c.extend(begin.clone());
    c.extend([
        W::LocalGet(handle),
        W::RefAsNonNull,
        W::LocalGet(i),
        W::I32Const(1),
        W::I32Sub,
        W::Call(l.import(Import::ZonedCustomValue)),
        W::LocalSet(start),
        W::LocalSet(value),
        W::LocalGet(start),
        W::I32Const(0),
        W::I32LtS,
        W::BrIf(0),
        W::LocalGet(map),
        W::LocalGet(key),
        W::LocalGet(value),
        W::Call(instant::static_call(
            class,
            BOXED,
            "valueOf",
            "(J)Ljava/lang/Long;",
            l,
        )?),
        W::Call(virtual_call(
            MAP,
            "put",
            "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
            l,
        )?),
        W::LocalTee(temp),
        W::RefIsNull,
        W::BrIf(0),
        W::LocalGet(temp),
        W::Call(unbox),
        W::LocalGet(value),
        W::I64Eq,
        W::BrIf(0),
        W::Call(concat::word("Text '", l)),
        W::LocalGet(text),
        W::Call(concat::word("' could not be parsed at index ", l)),
        W::LocalGet(start),
        W::Call(instant::static_call(
            class,
            Builtin::Wrapper(Primitive::Int),
            "toString",
            "(I)Ljava/lang/String;",
            l,
        )?),
        W::Call(l.concatenate_strings(4)),
        W::LocalSet(temp),
    ]);
    temporal::throw_parse_error(
        l.exception(Builtin::DateTimeParseException),
        W::LocalGet(temp),
        W::LocalGet(text),
        W::LocalGet(start),
        W::RefNull(NULL_REF),
        c,
    );
    c.extend(end.clone());
    exceptions::open_catch(c);
    // Transfer only unresolved ChronoField values. The normal parser keeps
    // completed dates and times on the partial accessor.
    let longs = l.classes.load("[J")?;
    let chrono = l.classes.load_builtin(Builtin::ChronoField);
    l.classes.load("[Ljava/time/temporal/ChronoField;")?;
    let array = l.classes.reference_array().unwrap();
    let count = Field::NAMES.len() as i32;
    c.extend([
        W::Call(instant::static_call(
            class,
            Builtin::ChronoField,
            "values",
            "()[Ljava/time/temporal/ChronoField;",
            l,
        )?),
        W::LocalSet(constants),
        W::LocalGet(handle),
        W::RefAsNonNull,
        W::I32Const(2 * count),
        W::LocalGet(week_slot),
        W::I32Const(10),
        W::I32Mul,
        W::I32Add,
        W::ArrayNewDefault(longs),
        W::LocalTee(buffer),
        cast(longs),
        W::Call(l.import(Import::ZonedRemainingFields)),
    ]);
    // Provider maps also expose localized week fields. Use the cached
    // WeekFields.of(locale) keys shared with formatting and application code.
    let mut loop_fields = vec![
        W::I32Const(0),
        W::LocalSet(i),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(i),
        W::I32Const(2),
        W::I32Mul,
        W::LocalTee(start),
        W::LocalGet(buffer),
        cast(longs),
        W::ArrayLen,
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(i),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(i),
    ];
    // On the return pass read all standard keys, including fields
    // introduced by a resolver, plus week keys present in the input.
    let mut return_fields = loop_fields.clone();
    return_fields.extend([
        W::LocalGet(i),
        W::I32Const(count),
        W::I32GtU,
        W::If(BlockType::Empty),
        W::LocalGet(buffer),
        cast(longs),
        W::LocalGet(start),
        W::ArrayGet(longs),
        W::I64Eqz,
        W::BrIf(1),
        W::End,
    ]);
    loop_fields.extend([
        W::LocalGet(buffer),
        cast(longs),
        W::LocalGet(start),
        W::ArrayGet(longs),
        W::I64Eqz,
        W::BrIf(0),
    ]);
    let mut keys = vec![
        W::LocalGet(i),
        W::I32Const(count),
        W::I32LeU,
        W::If(BlockType::Empty),
        W::LocalGet(constants),
        cast(array),
        W::LocalGet(i),
        W::I32Const(1),
        W::I32Sub,
        W::ArrayGet(array),
        W::LocalSet(key),
        W::Else,
        W::LocalGet(i),
        W::I32Const(count + 1),
        W::I32Sub,
        W::LocalSet(week_slot),
    ];
    fields::week_key(class, week_slot, key, l, &mut keys)?;
    keys.push(W::End);
    return_fields.extend(keys.clone());
    c.extend(loop_fields);
    c.extend(keys);
    c.extend([
        W::LocalGet(map),
        W::LocalGet(key),
        W::LocalGet(buffer),
        cast(longs),
        W::LocalGet(start),
        W::I32Const(1),
        W::I32Add,
        W::ArrayGet(longs),
        W::LocalSet(value),
        W::LocalGet(buffer),
        cast(longs),
        W::LocalGet(start),
        W::ArrayGet(longs),
        W::I64Const(2),
        W::I64Eq,
        W::If(BlockType::Empty),
    ]);
    field(class, formatters::CHRONOLOGY, 0, c);
    fields::reduced_base(class, key, l, c)?;
    // For a non-positive base, subtract the two-digit value.
    // Use signed division (toward zero) to obtain the century.
    c.extend([
        W::I64ExtendI32S,
        W::LocalTee(initial_day),
        W::I64Const(100),
        W::I64DivS,
        W::I64Const(100),
        W::I64Mul,
        W::LocalGet(value),
        W::I64Const(100),
        W::I64RemS,
        W::I64Const(1),
        W::I64Const(-1),
        W::LocalGet(initial_day),
        W::I64Const(0),
        W::I64GtS,
        W::Select,
        W::I64Mul,
        W::I64Add,
        W::LocalTee(value),
        W::LocalGet(initial_day),
        W::I64LtS,
        W::If(BlockType::Empty),
        W::LocalGet(value),
        W::I64Const(100),
        W::I64Add,
        W::LocalSet(value),
        W::End,
        W::End,
        W::LocalGet(value),
        W::Call(instant::static_call(
            class,
            BOXED,
            "valueOf",
            "(J)Ljava/lang/Long;",
            l,
        )?),
        W::Call(virtual_call(
            MAP,
            "put",
            "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
            l,
        )?),
        W::Drop,
    ]);
    c.extend(end.clone());
    // A successful custom-field pass can create new calendar fields. Run
    // resolveDate once more in that case, without replaying custom resolvers.
    c.extend([W::Block(BlockType::Empty), W::Loop(BlockType::Empty)]);
    c.extend(application.clone());
    c.push(W::If(BlockType::Empty));
    field(class, formatters::CHRONOLOGY, 0, c);
    c.push(W::LocalGet(map));
    field(class, formatters::RESOLVER, 0, c);
    let date = local_date::Class::Chrono.builtin();
    c.extend([
        W::Call(virtual_call(
            Chronology.builtin(),
            "resolveDate",
            resolve_date::DESC,
            l,
        )?),
        W::LocalTee(temp),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    accept_date(parsed, result, temp, key, l, c)?;
    c.extend([
        W::LocalGet(handle),
        W::RefAsNonNull,
        W::LocalGet(temp),
        W::Call(virtual_call(date, "toEpochDay", "()J", l)?),
        W::LocalTee(initial_day),
        W::I64Const(crate::wasm::archive_runtime::chrono::ABSENT),
        W::RefNull(ARRAY_HEAP),
        W::I32Const(release),
        W::Call(l.import(Import::ZonedTemporalAttach)),
        W::LocalSet(handle),
        W::LocalGet(result),
        cast(parsed),
        W::LocalGet(handle),
        W::StructSet {
            struct_type_index: parsed,
            field_index: 0,
        },
        W::End,
        W::End,
    ]);
    c.extend([W::LocalGet(changes), W::BrIf(1)]);
    // Restart after a resolver removes its key or supplies a date/time.
    // This also picks up new application fields introduced by a resolver.
    let iter = Builtin::Collections(Collection::Iterator);
    c.extend([
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(changes),
        W::I32Const(50),
        W::I32GeU,
        W::If(BlockType::Empty),
    ]);
    throw_message(
        Builtin::DateTimeException,
        concat::word(
            "One of the parsed fields has an incorrectly implemented resolve method",
            l,
        ),
        l,
        c,
    );
    c.extend([
        W::End,
        W::LocalGet(map),
        W::Call(virtual_call(MAP, "keySet", "()Ljava/util/Set;", l)?),
        W::Call(virtual_call(
            Builtin::Collections(Collection::Set),
            "iterator",
            "()Ljava/util/Iterator;",
            l,
        )?),
        W::LocalSet(other),
        W::Loop(BlockType::Empty),
        W::LocalGet(other),
        W::Call(virtual_call(iter, "hasNext", "()Z", l)?),
        W::I32Eqz,
        W::BrIf(2),
        W::LocalGet(other),
        W::Call(virtual_call(iter, "next", "()Ljava/lang/Object;", l)?),
        W::LocalTee(key),
        W::RefTestNonNull(HeapType::Concrete(chrono)),
        W::BrIf(0),
        W::LocalGet(key),
        W::LocalGet(map),
        W::LocalGet(result),
    ]);
    field(class, formatters::RESOLVER, 0, c);
    const RESOLVE: &str = "(Ljava/util/Map;Ljava/time/temporal/TemporalAccessor;Ljava/time/format/ResolverStyle;)Ljava/time/temporal/TemporalAccessor;";
    c.extend([
        W::Call(virtual_call(TEMPORAL_FIELD, "resolve", RESOLVE, l)?),
        W::LocalTee(temp),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(map),
        W::LocalGet(key),
        W::Call(get),
        W::RefIsNull,
        W::I32Eqz,
        W::BrIf(1),
        W::Else,
        W::I32Const(0),
    ]);
    for valid in [
        Chrono.builtin(),
        Builtin::ChronoLocalDateTime,
        local_date::Class::Chrono.builtin(),
        Builtin::LocalTime,
    ] {
        c.push(W::LocalGet(temp));
        let target = l.classes.load_builtin(valid);
        l.type_test(target, c);
        c.push(W::I32Or);
    }
    c.extend([W::I32Eqz, W::If(BlockType::Empty)]);
    throw_message(
        Builtin::DateTimeException,
        concat::word(
            "Method resolve() can only return ChronoZonedDateTime, ChronoLocalDateTime, ChronoLocalDate or LocalTime",
            l,
        ),
        l,
        c,
    );
    c.push(W::End);
    // A zoned or local timestamp also resolves a calendar date. Keep the
    // original object for zone and time extraction below.
    c.extend([W::LocalGet(temp), W::LocalSet(other)]);
    for (kind, method, desc) in [
        (
            Chrono.builtin(),
            "toLocalDateTime",
            "()Ljava/time/chrono/ChronoLocalDateTime;",
        ),
        (
            Builtin::ChronoLocalDateTime,
            "toLocalDate",
            "()Ljava/time/chrono/ChronoLocalDate;",
        ),
    ] {
        c.push(W::LocalGet(other));
        let ty = l.classes.load_builtin(kind);
        l.type_test(ty, c);
        c.extend([
            W::If(BlockType::Empty),
            W::LocalGet(other),
            W::Call(virtual_call(kind, method, desc, l)?),
            W::LocalSet(other),
            W::End,
        ]);
    }
    c.push(W::LocalGet(other));
    let date_ty = l.classes.load_builtin(date);
    l.type_test(date_ty, c);
    c.push(W::If(BlockType::Empty));
    c.extend(application.clone());
    c.push(W::If(BlockType::Empty));
    accept_date(parsed, result, other, key, l, c)?;
    c.extend([
        W::LocalGet(other),
        W::Call(virtual_call(date, "toEpochDay", "()J", l)?),
        W::LocalSet(initial_day),
        W::Else,
    ]);
    check_chronology(parsed, result, other, key, l, c)?;
    c.extend([
        W::End,
        W::End,
        W::LocalGet(result),
        cast(parsed),
    ]);
    field(parsed, 0, result, c);
    c.push(W::RefAsNonNull);
    for f in [Field::EpochDay, Field::NanoOfDay] {
        c.push(W::LocalGet(temp));
        chrono_field(f, l, c);
        c.extend([
            W::Call(virtual_call(ACCESSOR, "isSupported", SUPPORTS, l)?),
            W::If(BlockType::Result(ValType::I64)),
            W::LocalGet(temp),
        ]);
        chrono_field(f, l, c);
        c.extend([
            W::Call(virtual_call(ACCESSOR, "getLong", LONG, l)?),
            W::Else,
            W::I64Const(crate::wasm::archive_runtime::chrono::ABSENT),
            W::End,
        ]);
    }
    // A zoned result also participates in instant resolution. The host
    // checks it against any previously parsed or overridden zone.
    c.push(W::LocalGet(temp));
    let zoned = l.classes.load_builtin(Chrono.builtin());
    l.type_test(zoned, c);
    c.extend([
        W::If(BlockType::Result(ValType::Ref(RefType::ARRAYREF))),
        W::LocalGet(result),
        cast(parsed),
        W::LocalGet(temp),
        W::Call(virtual_call(Chrono.builtin(), "getZone", GET_ZONE, l)?),
        W::StructSet {
            struct_type_index: parsed,
            field_index: 1,
        },
    ]);
    formatters::zone_text(|c| field(parsed, 1, result, c), l, c)?;
    c.extend([
        W::Else,
        W::RefNull(ARRAY_HEAP),
        W::End,
        W::I32Const(release),
        W::Call(l.import(Import::ZonedTemporalAttach)),
        W::LocalTee(handle),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    throw_message(
        Builtin::DateTimeException,
        concat::word("Conflict found during field resolution", l),
        l,
        c,
    );
    c.extend([
        W::End,
        W::LocalGet(handle),
        W::StructSet {
            struct_type_index: parsed,
            field_index: 0,
        },
    ]);
    c.extend([
        W::End,
        W::LocalGet(changes),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(changes),
        W::Br(1),
        W::End,
        W::End,
        W::End,
        W::LocalGet(changes),
        W::BrIf(0),
        W::End,
        W::End,
        W::LocalGet(changes),
    ]);
    c.extend(application);
    c.extend([W::I32Or, W::If(BlockType::Empty)]);
    field(parsed, PROVIDER_DATE, result, c);
    c.push(W::LocalSet(other));
    c.extend(return_fields);
    c.extend([
        W::LocalGet(map),
        W::LocalGet(key),
        W::Call(get),
        W::LocalSet(temp),
    ]);
    check_provider_field(class, other, key, temp, value, l, c)?;
    c.extend([
        W::LocalGet(buffer),
        cast(longs),
        W::LocalGet(start),
        W::LocalGet(temp),
        W::RefIsNull,
        W::I32Eqz,
        W::I64ExtendI32U,
        W::ArraySet(longs),
        W::LocalGet(temp),
        W::RefIsNull,
        W::BrIf(0),
        W::LocalGet(buffer),
        cast(longs),
        W::LocalGet(start),
        W::I32Const(1),
        W::I32Add,
        W::LocalGet(temp),
        W::Call(unbox),
        W::ArraySet(longs),
    ]);
    c.extend(end.clone());
    c.extend([
        W::LocalGet(handle),
        W::RefAsNonNull,
        W::LocalGet(buffer),
        cast(longs),
    ]);
    field(class, formatters::RESOLVER, 0, c);
    c.extend([
        W::Call(virtual_call(Builtin::Enum, "ordinal", "()I", l)?),
        W::I32Const(release),
        W::Call(l.import(Import::ZonedResolveChanges)),
        W::LocalTee(handle),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    throw_message(
        Builtin::DateTimeException,
        concat::word("Conflict found during field resolution", l),
        l,
        c,
    );
    c.extend([
        W::End,
        W::LocalGet(result),
        cast(parsed),
        W::LocalGet(handle),
        W::StructSet {
            struct_type_index: parsed,
            field_index: 0,
        },
        W::End,
    ]);
    // SMART 24:00 and lenient times can carry into another date.
    // Perform the same day adjustment on the provider's date object.
    field(parsed, PROVIDER_DATE, result, c);
    c.extend([
        W::LocalTee(other),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(handle),
        W::RefAsNonNull,
        W::I32Const(Field::EpochDay as i32),
        W::I32Const(release),
        W::Call(l.import(Import::ZonedTemporalFieldValue)),
        W::Drop,
        W::LocalGet(initial_day),
        W::I64Sub,
        W::LocalTee(value),
        W::I64Eqz,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(result),
        cast(parsed),
        W::LocalGet(other),
        W::LocalGet(value),
    ]);
    // OpenJDK adds an ISO Period, allowing the provider to reject
    // incompatible chronologies or override plus(TemporalAmount).
    c.extend([
        W::I32WrapI64,
        W::Call(instant::static_call(
            class,
            Builtin::Period,
            "ofDays",
            "(I)Ljava/time/Period;",
            l,
        )?),
        W::Call(virtual_call(
            date,
            "plus",
            "(Ljava/time/temporal/TemporalAmount;)Ljava/time/chrono/ChronoLocalDate;",
            l,
        )?),
        W::StructSet {
            struct_type_index: parsed,
            field_index: PROVIDER_DATE,
        },
        W::End,
        W::End,
    ]);
    // Check remaining values against the resolved calendar date and time.
    for (f, owner) in [
        (Field::EpochDay, local_date::Class::Date.builtin()),
        (Field::NanoOfDay, Builtin::LocalTime),
    ] {
        c.extend([
            W::LocalGet(handle),
            W::RefAsNonNull,
            W::I32Const(f as i32),
            W::I32Const(release),
            W::Call(l.import(Import::ZonedTemporalFieldValue)),
            W::LocalSet(start),
            W::LocalSet(value),
            W::LocalGet(start),
            W::If(BlockType::Empty),
            W::LocalGet(value),
            W::StructNew(l.builtin_instance(owner)),
            W::LocalSet(other),
        ]);
        c.extend(begin.clone());
        c.extend([
            W::LocalGet(map),
            W::LocalGet(key),
            W::Call(get),
            W::LocalTee(temp),
            W::RefIsNull,
            W::BrIf(0),
            W::LocalGet(other),
            W::LocalGet(key),
            W::Call(virtual_call(ACCESSOR, "isSupported", SUPPORTS, l)?),
            W::I32Eqz,
            W::BrIf(0),
            W::LocalGet(other),
            W::LocalGet(key),
            W::Call(virtual_call(ACCESSOR, "getLong", LONG, l)?),
            W::LocalGet(temp),
            W::Call(unbox),
            W::I64Ne,
            W::If(BlockType::Empty),
        ]);
        throw_message(
            Builtin::DateTimeException,
            concat::word("Conflict found during field resolution", l),
            l,
            c,
        );
        c.push(W::End);
        c.extend(end.clone());
        c.push(W::End);
    }
    c.push(W::Br(2));
    close_parse_catch(text, temp, key, l, c)?;
    c.extend([W::End, W::LocalGet(result)]);
    Ok(vec![
        PAYLOAD,
        PAYLOAD,
        ValType::I64,
        ValType::I32,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        ValType::I32,
        ValType::I32,
        ValType::I64,
        ValType::I32,
    ])
}

// Check the effective calendar (parsed chronology, override, or ISO)
// before reducing a custom date to an epoch day.
fn check_chronology<R: Read + Seek>(
    parsed: u32,
    result: u32,
    candidate: u32,
    scratch: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let equals = virtual_call(Builtin::Object, "equals", "(Ljava/lang/Object;)Z", l)?;
    let string = l.object_to_string()?;
    let error = l.exception(Builtin::DateTimeException);
    field(parsed, CALENDAR, result, c);
    c.extend([
        W::LocalGet(candidate),
        W::Call(virtual_call(
            local_date::Class::Chrono.builtin(),
            "getChronology",
            "()Ljava/time/chrono/Chronology;",
            l,
        )?),
        W::Call(equals),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::Call(concat::word(
            "ChronoLocalDate must use the effective parsed chronology: ",
            l,
        )),
    ]);
    field(parsed, CALENDAR, result, c);
    c.extend([
        W::Call(string),
        W::Call(l.concatenate_strings(2)),
        W::LocalSet(scratch),
    ]);
    exceptions::throw_new_with_message(error, W::LocalGet(scratch), c);
    c.push(W::End);
    Ok(())
}

// Preserve the first resolved date and compare later results in Java,
// where the provider defines both chronology identity and date equality.
fn accept_date<R: Read + Seek>(
    parsed: u32,
    result: u32,
    candidate: u32,
    scratch: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let equals = virtual_call(Builtin::Object, "equals", "(Ljava/lang/Object;)Z", l)?;
    let string = l.object_to_string()?;
    let error = l.exception(Builtin::DateTimeException);
    field(parsed, PROVIDER_DATE, result, c);
    c.extend([W::LocalTee(scratch), W::RefIsNull, W::If(BlockType::Empty)]);
    check_chronology(parsed, result, candidate, scratch, l, c)?;
    c.extend([
        W::LocalGet(result),
        cast(parsed),
        W::LocalGet(candidate),
        W::StructSet {
            struct_type_index: parsed,
            field_index: PROVIDER_DATE,
        },
        W::Else,
        W::LocalGet(scratch),
        W::LocalGet(candidate),
        W::Call(equals),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::Call(concat::word(
            "Conflict found: Fields resolved to two different dates: ",
            l,
        )),
        W::LocalGet(scratch),
        W::Call(string),
        W::Call(concat::word(" ", l)),
        W::LocalGet(candidate),
        W::Call(string),
        W::Call(l.concatenate_strings(4)),
        W::LocalSet(scratch),
    ]);
    exceptions::throw_new_with_message(error, W::LocalGet(scratch), c);
    c.extend([W::End, W::End]);
    Ok(())
}

pub(in crate::wasm::bytecode::zoned_date_time) fn close_parse_catch<R: Read + Seek>(
    text: u32,
    temp: u32,
    key: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    exceptions::close_catch(c);
    c.extend([
        W::LocalTee(temp),
        W::RefTestNonNull(HeapType::Concrete(l.exception(Builtin::RuntimeException))),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(temp),
        W::Throw(TAG),
        W::End,
        W::Call(concat::word("Text '", l)),
        W::LocalGet(text),
        W::Call(concat::word("' could not be parsed: ", l)),
        W::LocalGet(temp),
        W::Call(virtual_call(
            Builtin::Throwable,
            "getMessage",
            "()Ljava/lang/String;",
            l,
        )?),
        W::LocalTee(key),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        W::Call(concat::word("null", l)),
        W::Else,
        W::LocalGet(key),
        W::End,
        W::Call(l.concatenate_strings(4)),
        W::LocalSet(key),
    ]);
    temporal::throw_parse_error(
        l.exception(Builtin::DateTimeParseException),
        W::LocalGet(key),
        W::LocalGet(text),
        W::I32Const(0),
        W::LocalGet(temp),
        c,
    );
    Ok(())
}

// Cross-check the remaining ChronoFields on the actual calendar date. The
// provider can define different field values for the same ISO epoch day.
fn check_provider_field<R: Read + Seek>(
    class: u32,
    date: u32,
    key: u32,
    expected: u32,
    actual: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    c.extend([
        W::Block(BlockType::Empty),
        W::LocalGet(date),
        W::RefIsNull,
        W::BrIf(0),
        W::LocalGet(expected),
        W::RefIsNull,
        W::BrIf(0),
        W::LocalGet(date),
        W::LocalGet(key),
        W::Call(virtual_call(ACCESSOR, "isSupported", SUPPORTS, l)?),
        W::I32Eqz,
        W::BrIf(0),
    ]);
    // A field that claims support but cannot be read stays unresolved.
    c.push(W::Block(BlockType::Empty));
    exceptions::open_catch(c);
    c.extend([
        W::LocalGet(date),
        W::LocalGet(key),
        W::Call(virtual_call(ACCESSOR, "getLong", LONG, l)?),
        W::LocalSet(actual),
        W::Br(2),
    ]);
    exceptions::close_catch(c);
    c.extend([
        W::LocalTee(key),
        W::RefTestNonNull(HeapType::Concrete(l.exception(Builtin::RuntimeException))),
        W::BrIf(1),
        W::LocalGet(key),
        W::Throw(TAG),
        W::End,
    ]);
    let show = virtual_call(Builtin::Object, "toString", GET_ID, l)?;
    let number = instant::static_call(class, BOXED, "toString", "(J)Ljava/lang/String;", l)?;
    c.extend([
        W::LocalGet(actual),
        W::LocalGet(expected),
        W::Call(virtual_call(BOXED, "longValue", "()J", l)?),
        W::I64Ne,
        W::If(BlockType::Empty),
        W::Call(concat::word("Conflict found: Field ", l)),
        W::LocalGet(key),
        W::Call(show),
        W::Call(concat::word(" ", l)),
        W::LocalGet(actual),
        W::Call(number),
        W::Call(concat::word(" differs from ", l)),
        W::LocalGet(key),
        W::Call(show),
        W::Call(concat::word(" ", l)),
        W::LocalGet(expected),
        W::Call(show),
        W::Call(concat::word(" derived from ", l)),
        W::LocalGet(date),
        W::Call(show),
        W::Call(l.concatenate_strings(10)),
        W::LocalSet(key),
    ]);
    exceptions::throw_new_with_message(
        l.exception(Builtin::DateTimeException),
        W::LocalGet(key),
        c,
    );
    c.extend([W::End, W::RefNull(NULL_REF), W::LocalSet(expected), W::End]);
    Ok(())
}
