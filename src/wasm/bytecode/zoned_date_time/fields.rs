//! Field objects live in the guest. Native patterns refer to them by slot,
//! so shared formatters never hold application objects or mutable input values.
use super::*;
use crate::wasm::bytecode::collections::{self, Class as Collection};
const LIST: Builtin = Builtin::Collections(Collection::ArrayList);
const BUILDER_FIELDS: u32 = 1;
pub(super) const FORMAT_FIELDS: u32 = 6;
const GET: &str = "(I)Ljava/lang/Object;";
use crate::wasm::bytecode::Code;

pub(super) fn selector(chrono: u32, c: &mut Code) {
    c.extend([
        W::LocalGet(1),
        W::RefTestNonNull(HeapType::Concrete(chrono)),
        W::If(BlockType::Result(ValType::I32)),
    ]);
    field(chrono, 1, 1, c);
    c.extend([W::Else, W::I32Const(-1), W::End]);
}

// Run after successful construction only. User map iteration and range()
// can throw or reenter the builder.
pub(super) fn record<R: Read + Seek>(
    class: u32,
    temp: u32,
    compose: bool,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let formatter = l.classes.load_builtin(Formatter.builtin());
    if compose {
        field(formatter, FORMAT_FIELDS, 1, c);
        c.push(W::RefIsNull);
    } else {
        c.extend([
            W::LocalGet(1),
            W::RefTestNonNull(HeapType::Concrete(
                l.classes.load_builtin(Builtin::ChronoField),
            )),
        ]);
    }
    c.extend([W::I32Eqz, W::If(BlockType::Empty)]);
    record_object(class, temp, compose, 1, l, c)?;
    c.push(W::End);
    Ok(())
}

// Reduced base dates share the guest reference list with application fields.
pub(super) fn record_object<R: Read + Seek>(
    class: u32,
    temp: u32,
    compose: bool,
    source: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let formatter = l.classes.load_builtin(Formatter.builtin());
    field(class, BUILDER_FIELDS, 0, c);
    let (list, init) = collections::constructor(class, LIST, "()V", l)?;
    c.extend([
        W::LocalTee(temp),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::StructNewDefault(list),
        W::LocalTee(temp),
        W::Call(init),
        W::LocalGet(0),
        cast(class),
        W::LocalGet(temp),
        W::StructSet {
            struct_type_index: class,
            field_index: BUILDER_FIELDS,
        },
        W::End,
        W::LocalGet(temp),
    ]);
    if compose {
        field(formatter, FORMAT_FIELDS, 1, c);
        c.push(W::Call(virtual_call(
            LIST,
            "addAll",
            "(Ljava/util/Collection;)Z",
            l,
        )?));
    } else {
        c.extend([
            W::LocalGet(source),
            W::Call(virtual_call(LIST, "add", "(Ljava/lang/Object;)Z", l)?),
        ]);
    }
    c.push(W::Drop);
    Ok(())
}

pub(super) fn snapshot<R: Read + Seek>(class: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    field(class, BUILDER_FIELDS, 0, c);
    c.extend([
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        W::RefNull(NULL_REF),
        W::Else,
    ]);
    field(class, BUILDER_FIELDS, 0, c);
    c.extend([
        W::Call(virtual_call(LIST, "clone", "()Ljava/lang/Object;", l)?),
        W::End,
    ]);
    Ok(())
}

// Stack: effective chronology -> year (or year of era) on ISO 2000-01-01.
// Both parsing and formatting must honor provider overrides and exceptions.
pub(super) fn reduced_base<R: Read + Seek>(
    class: u32,
    key: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    c.extend([
        W::I64Const(10957),
        W::Call(instant::static_call(
            class,
            local_date::Class::Date.builtin(),
            "ofEpochDay",
            "(J)Ljava/time/LocalDate;",
            l,
        )?),
        W::Call(virtual_call(
            Chronology.builtin(),
            "date",
            "(Ljava/time/temporal/TemporalAccessor;)Ljava/time/chrono/ChronoLocalDate;",
            l,
        )?),
        W::LocalGet(key),
        W::Call(virtual_call(
            Builtin::Temporal(temporal::Class::Accessor),
            "get",
            "(Ljava/time/temporal/TemporalField;)I",
            l,
        )?),
    ]);
    Ok(())
}

// Ask WeekFields for the canonical field so providers can observe its
// identity or supply their own getLong implementation.
pub(super) fn week_key<R: Read + Seek>(
    class: u32,
    pos: u32,
    key: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    use crate::wasm::archive_runtime::chrono::week::Field;
    formatters::locale(class, l, c);
    c.extend([
        W::Call(instant::static_call(
            class,
            Builtin::WeekFields,
            "of",
            "(Ljava/util/Locale;)Ljava/time/temporal/WeekFields;",
            l,
        )?),
        W::LocalSet(key),
        W::Block(BlockType::Result(PAYLOAD)),
    ]);
    for (field, name) in [
        (Field::Day, "dayOfWeek"),
        (Field::Month, "weekOfMonth"),
        (Field::WeekBased, "weekOfWeekBasedYear"),
        (Field::WeekBasedYear, "weekBasedYear"),
    ] {
        c.extend([
            W::LocalGet(pos),
            W::I32Const(field as i32),
            W::I32Eq,
            W::If(BlockType::Empty),
            W::LocalGet(key),
            W::Call(virtual_call(
                Builtin::WeekFields,
                name,
                "()Ljava/time/temporal/TemporalField;",
                l,
            )?),
            W::Br(1),
            W::End,
        ]);
    }
    c.extend([W::Unreachable, W::End, W::LocalSet(key)]);
    Ok(())
}

// Read the guest date only on request. Never retain a guest reference on the host.
pub(super) fn base_day<R: Read + Seek>(
    class: u32,
    format: u32,
    slot: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    field(class, FORMAT_FIELDS, format, c);
    c.extend([
        W::LocalGet(slot),
        W::Call(virtual_call(LIST, "get", GET, l)?),
        W::Call(virtual_call(
            local_date::Class::Chrono.builtin(),
            "toEpochDay",
            "()J",
            l,
        )?),
    ]);
    Ok(())
}

pub(super) fn render<R: Read + Seek>(
    class: u32,
    append: Option<u32>,
    l: &mut Linker<R>,
    locals: &mut Vec<ValType>,
    c: &mut Code,
) -> Result<()> {
    use formatters::{STATUS, TEXT};
    use wasm_encoder::RefType;
    let cursor = locals.len() as u32 + 2 + u32::from(append.is_some());
    let (pos, key, present, number) = (cursor + 1, cursor + 2, cursor + 3, cursor + 4);
    let (template, prefix, suffix) = (cursor + 5, cursor + 6, cursor + 7);
    let (program, receiver) = (cursor + 8, cursor + 9);
    let array = ValType::Ref(RefType::ARRAYREF);
    locals.extend([
        ValType::Ref(RefType::EXTERNREF),
        ValType::I32,
        PAYLOAD,
        ValType::I32,
        ValType::I64,
        array,
        array,
        array,
        ValType::Ref(RefType::EXTERNREF),
        PAYLOAD,
    ]);
    let accessor = Builtin::Temporal(temporal::Class::Accessor);
    let string = l.runtime_string();
    c.extend([
        W::Call(l.import(Import::ZonedStartFieldsFrom)),
        W::LocalSet(cursor),
    ]);
    // Predefined formatters have no pattern handle. Only an application
    // calendar needs to expand them into a sequence of field requests.
    field(class, formatters::PROGRAM, 0, c);
    c.extend([W::LocalTee(program), W::RefIsNull, W::If(BlockType::Empty)]);
    field(class, STYLE, 0, c);
    c.extend([
        W::I32Const(-1),
        W::I32Xor,
        W::Call(l.format_locale()),
        W::RefCastNonNull(HeapType::Abstract {
            shared: false,
            ty: wasm_encoder::AbstractHeapType::Struct,
        }),
        W::I32Const(i32::from(l.classes.target_release())),
        W::Call(l.import(Import::ZonedPatternPreset)),
        W::LocalSet(program),
        W::End,
    ]);
    // Cache a private values() snapshot, never exposed to guest code.
    let ty = l.classes.load("[Ljava/time/temporal/ChronoField;")?;
    let constants = l.global(crate::wasm::bytecode::Value::Ref(ty));
    let field_array = l.classes.reference_array().unwrap();
    empty_chars(l, c)?;
    c.extend([
        W::LocalSet(template),
        W::I32Const(-1),
        W::LocalSet(present),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(template),
        W::RefAsNonNull,
    ]);
    c.push(W::LocalGet(program));
    c.extend([
        W::RefAsNonNull,
        W::LocalGet(cursor),
        W::RefAsNonNull,
        W::LocalGet(present),
        W::LocalGet(number),
        W::Call(l.import(Import::ZonedStepFields)),
        W::LocalSet(STATUS),
        W::LocalSet(pos),
        W::LocalSet(suffix),
        W::LocalSet(prefix),
    ]);
    if let Some(append) = append {
        // An application field can inspect the StringBuilder. Apply any
        // rollback before exposing the new text or invoking the next field.
        let rewind = cursor + 10;
        locals.push(ValType::I32);
        let length = virtual_call(Builtin::StringBuilder, "length", "()I", l)?;
        let truncate = virtual_call(Builtin::StringBuilder, "setLength", "(I)V", l)?;
        c.extend([
            W::LocalGet(template),
            W::RefAsNonNull,
            W::LocalGet(cursor),
            W::RefAsNonNull,
            W::Call(l.import(Import::ZonedBuilderEdit)),
            W::LocalSet(rewind),
            W::LocalSet(TEXT),
            W::LocalGet(rewind),
            W::If(BlockType::Empty),
            W::LocalGet(2),
            W::LocalGet(2),
            W::Call(length),
            W::LocalGet(rewind),
            W::I32Sub,
            W::Call(truncate),
            W::End,
            W::LocalGet(TEXT),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::LocalGet(2),
            W::LocalGet(TEXT),
            W::RefCastNonNull(ARRAY_HEAP),
            W::StructNew(string),
            W::Call(append),
            W::Drop,
            W::End,
        ]);
    }
    c.extend([
        // Field requests use bit 2, optional bit 0, reduced bit 1.
        // Bit 3 requests a calendar type after a successful read.
        W::LocalGet(STATUS),
        W::I32Const(4),
        W::I32LtS,
        W::BrIf(1),
    ]);
    c.extend([
        W::LocalGet(STATUS),
        W::I32Const(abi::pattern::RENDER_DATE),
        W::I32Eq,
        W::If(BlockType::Empty),
    ]);
    base_day(class, 0, pos, l, c)?;
    c.extend([
        W::LocalSet(number),
        W::I32Const(1),
        W::LocalSet(present),
        W::Br(1),
        W::End,
    ]);
    // AM/PM already has its numeric value from the source time.
    c.extend([
        W::LocalGet(STATUS),
        W::I32Const(8),
        W::I32Eq,
        W::If(BlockType::Empty),
        W::I32Const(1),
        W::LocalSet(present),
        W::Else,
    ]);
    c.extend([
        W::LocalGet(STATUS),
        W::I32Const(16),
        W::I32And,
        W::If(BlockType::Empty),
    ]);
    // Quarters and ISO week dates use fixed field keys. Ordinary week
    // patterns instead derive their fields from the formatter locale.
    let quarter = abi::pattern::QUARTER_KEY;
    field(class, STYLE, 0, c);
    c.extend([
        W::I32Const(abi::ISO_WEEK_DATE),
        W::I32Eq,
        W::LocalGet(pos),
        W::I32Const(quarter),
        W::I32Eq,
        W::I32Or,
        W::If(BlockType::Empty),
        W::Block(BlockType::Result(PAYLOAD)),
    ]);
    use crate::wasm::archive_runtime::chrono::week::Field as Week;
    for (selector, owner, name) in [
        (quarter, Builtin::IsoField, "QUARTER_OF_YEAR"),
        (Week::WeekBasedYear as i32, Builtin::IsoField, "WEEK_BASED_YEAR"),
        (Week::WeekBased as i32, Builtin::IsoField, "WEEK_OF_WEEK_BASED_YEAR"),
        (Week::Day as i32, Builtin::ChronoField, "DAY_OF_WEEK"),
    ] {
        let constant = l.object_constant(owner, name);
        c.extend([
            W::LocalGet(pos), W::I32Const(selector), W::I32Eq,
            W::If(BlockType::Empty), W::Call(l.initialize(constant.owner)),
            W::GlobalGet(constant.index), W::Br(1), W::End,
        ]);
    }
    c.extend([W::Unreachable, W::End, W::LocalSet(key), W::Else]);
    week_key(class, pos, key, l, c)?;
    c.push(W::End);
    c.extend([
        W::LocalGet(formatters::PROVIDER_SOURCE),
        W::LocalSet(receiver),
        W::Else,
    ]);
    // Non-negative slots refer to application TemporalFields. A negative
    // selector carries the inverted ChronoField ordinal for the date provider.
    c.extend([
        W::LocalGet(pos),
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Empty),
        W::GlobalGet(constants),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::Call(instant::static_call(
            class,
            Builtin::ChronoField,
            "values",
            "()[Ljava/time/temporal/ChronoField;",
            l,
        )?),
        cast(ty),
        W::GlobalSet(constants),
        W::End,
        W::GlobalGet(constants),
        cast(field_array),
        W::LocalGet(pos),
        W::I32Const(-1),
        W::I32Xor,
        W::ArrayGet(field_array),
        W::LocalSet(key),
        W::LocalGet(formatters::PROVIDER_SOURCE),
        W::LocalSet(receiver),
        W::Else,
    ]);
    field(class, FORMAT_FIELDS, 0, c);
    c.extend([
        W::LocalGet(pos),
        W::Call(virtual_call(LIST, "get", GET, l)?),
        W::LocalSet(key),
        W::LocalGet(1),
        W::LocalSet(receiver),
        W::End,
        W::End,
        W::LocalGet(STATUS),
        W::I32Const(1),
        W::I32And,
        W::If(BlockType::Result(ValType::I32)),
        W::LocalGet(receiver),
        W::LocalGet(key),
        W::Call(virtual_call(
            accessor,
            "isSupported",
            "(Ljava/time/temporal/TemporalField;)Z",
            l,
        )?),
        W::Else,
        W::I32Const(1),
        W::End,
        W::LocalTee(present),
        W::If(BlockType::Empty),
        W::LocalGet(receiver),
        W::LocalGet(key),
        W::Call(virtual_call(
            accessor,
            "getLong",
            "(Ljava/time/temporal/TemporalField;)J",
            l,
        )?),
        W::LocalSet(number),
        W::LocalGet(STATUS),
        W::I32Const(2),
        W::I32And,
        W::If(BlockType::Empty),
        W::LocalGet(receiver),
        W::Call(instant::static_call(
            class,
            Chronology.builtin(),
            "from",
            "(Ljava/time/temporal/TemporalAccessor;)Ljava/time/chrono/Chronology;",
            l,
        )?),
    ]);
    reduced_base(class, key, l, c)?;
    // uu and yy both have a fixed maximum width of two digits.
    c.extend([
        W::Drop,
        W::End,
        W::End,
        W::End,
        W::LocalGet(STATUS),
        W::I32Const(8),
        W::I32And,
        W::LocalGet(present),
        W::I32Mul,
        W::If(BlockType::Empty),
    ]);
    formatters::provider_labels(class, present, TEXT, false, l, c)?;
    c.extend([
        W::End,
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(prefix),
        W::RefAsNonNull,
        W::StructNew(string),
        W::LocalSet(TEXT),
        W::LocalGet(STATUS),
        W::I32Const(abi::pattern::FIELD_NAME_FAILURE),
        W::I32Eq,
        W::If(BlockType::Empty),
        W::LocalGet(TEXT),
        W::LocalGet(key),
        W::Call(l.object_to_string()?),
        W::LocalGet(suffix),
        W::RefAsNonNull,
        W::StructNew(string),
        W::Call(l.concatenate_strings(3)),
        W::LocalSet(TEXT),
        W::I32Const(1),
        W::LocalSet(STATUS),
        W::End,
    ]);
    Ok(())
}
