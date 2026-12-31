//! DateTimeFormatter entry points that expose java.text adapters and parse cursors.
use super::*;
use crate::wasm::bytecode::{
    Code, NIL,
    collections::{self, Class as Coll},
    text,
};
use W::{Call, I32Const as Int, LocalGet as Get, LocalSet as Set, LocalTee as Tee};
use instant::static_call;
const POSITION: Builtin = Builtin::Text(text::Class::ParsePosition);
const QUERY: Builtin = Builtin::Temporal(temporal::Class::Query);
const ACCESS: Builtin = Builtin::Temporal(temporal::Class::Accessor);
const PARSE_POS: &str =
    "(Ljava/lang/CharSequence;Ljava/text/ParsePosition;)Ljava/time/temporal/TemporalAccessor;";
const PARSE: &str = "(Ljava/lang/CharSequence;)Ljava/time/temporal/TemporalAccessor;";
const FROM: &str = "(Ljava/time/temporal/TemporalAccessor;)Ljava/lang/Object;";
const EMPTY: BlockType = BlockType::Empty;
const OBJ: BlockType = BlockType::Result(PAYLOAD);

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Localized,
    Get,
    With(bool),
    Description,
    Position(bool),
    Best,
    Adapter(bool),
    Print,
    Read(bool),
}
impl Method {
    runtime_methods! {
        [pub(super) fn] class,name,descriptor=>Self;
        (Formatter,"parse"|"parseUnresolved",PARSE_POS)=>Self::Position(name=="parseUnresolved"),
        (Formatter,"parseBest","(Ljava/lang/CharSequence;[Ljava/time/temporal/TemporalQuery;)Ljava/time/temporal/TemporalAccessor;")=>Self::Best,
        (Formatter,"toFormat","()Ljava/text/Format;")=>Self::Adapter(false),
        (Formatter,"toFormat","(Ljava/time/temporal/TemporalQuery;)Ljava/text/Format;")=>Self::Adapter(true),
        (Formatter,"localizedBy","(Ljava/util/Locale;)Ljava/time/format/DateTimeFormatter;")=>Self::Localized,
        (Formatter,"toString","()Ljava/lang/String;")=>Self::Description,
        (Formatter,"getResolverFields","()Ljava/util/Set;")=>Self::Get,
        (Formatter,"withResolverFields","(Ljava/util/Set;)Ljava/time/format/DateTimeFormatter;")=>Self::With(false),
        (Formatter,"withResolverFields","([Ljava/time/temporal/TemporalField;)Ljava/time/format/DateTimeFormatter;")=>Self::With(true),
        (FormatAdapter,"format","(Ljava/lang/Object;Ljava/lang/StringBuffer;Ljava/text/FieldPosition;)Ljava/lang/StringBuffer;")=>Self::Print,
        (FormatAdapter,"parseObject","(Ljava/lang/String;Ljava/text/ParsePosition;)Ljava/lang/Object;")=>Self::Read(true),
        (FormatAdapter,"parseObject","(Ljava/lang/String;)Ljava/lang/Object;")=>Self::Read(false),
    }
    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        l: &mut Linker<R>,
        c: &mut Code,
    ) -> Result<Vec<ValType>> {
        match self {
            Self::Localized => {
                require_nonnull(1, "locale", l, c);
                c.extend([
                    Get(0),
                    Get(1),
                    Call(virtual_call(
                        Formatter.builtin(),
                        "withLocale",
                        "(Ljava/util/Locale;)Ljava/time/format/DateTimeFormatter;",
                        l,
                    )?),
                    Get(1),
                    Call(static_call(
                        class,
                        DecimalStyle.builtin(),
                        "of",
                        "(Ljava/util/Locale;)Ljava/time/format/DecimalStyle;",
                        l,
                    )?),
                    Call(virtual_call(
                        Formatter.builtin(),
                        "withDecimalStyle",
                        "(Ljava/time/format/DecimalStyle;)Ljava/time/format/DateTimeFormatter;",
                        l,
                    )?),
                    Get(1),
                    Call(static_call(
                        class,
                        Chronology.builtin(),
                        "ofLocale",
                        "(Ljava/util/Locale;)Ljava/time/chrono/Chronology;",
                        l,
                    )?),
                    Call(virtual_call(
                        Formatter.builtin(),
                        "withChronology",
                        "(Ljava/time/chrono/Chronology;)Ljava/time/format/DateTimeFormatter;",
                        l,
                    )?),
                    Set(0),
                    Get(1),
                    W::RefCastNonNull(HeapType::Abstract {
                        shared: false,
                        ty: wasm_encoder::AbstractHeapType::Struct,
                    }),
                ]);
                empty_chars(l, c)?;
                c.extend([
                    Int(l.classes.target_release().into()),
                    Call(l.import(Import::LocaleTimeZone)),
                    Tee(1),
                    W::RefIsNull,
                    W::If(OBJ),
                    Get(0),
                    W::Else,
                    Get(0),
                    Get(1),
                    W::RefCastNonNull(ARRAY_HEAP),
                    W::StructNew(l.runtime_string()),
                    Call(static_call(
                        class,
                        ZoneId.builtin(),
                        "of",
                        "(Ljava/lang/String;)Ljava/time/ZoneId;",
                        l,
                    )?),
                    Call(virtual_call(
                        Formatter.builtin(),
                        "withZone",
                        "(Ljava/time/ZoneId;)Ljava/time/format/DateTimeFormatter;",
                        l,
                    )?),
                    W::End,
                ]);
            }
            Self::Description => {
                empty_chars(l, c)?;
                let string = l.runtime_string();
                c.extend([
                    Set(1),
                    W::Block(BlockType::Empty),
                    W::Loop(BlockType::Empty),
                    Get(1),
                    W::RefCastNonNull(ARRAY_HEAP),
                ]);
                field(class, STYLE, 0, c);
                field(class, formatters::PROGRAM, 0, c);
                c.extend([
                    Get(3),
                    Call(l.import(Import::ZonedDescription)),
                    Set(3),
                    Set(2),
                    Set(1),
                    Get(3),
                    W::RefIsNull,
                    W::BrIf(1),
                ]);
                field(class, fields::FORMAT_FIELDS, 0, c);
                c.extend([
                    Get(2),
                    Call(virtual_call(
                        Builtin::Collections(Coll::ArrayList),
                        "get",
                        "(I)Ljava/lang/Object;",
                        l,
                    )?),
                    Call(static_call(
                        class,
                        Builtin::String,
                        "valueOf",
                        "(Ljava/lang/Object;)Ljava/lang/String;",
                        l,
                    )?),
                    Set(1),
                ]);
                field(string, 0, 1, c);
                c.extend([
                    Set(1),
                    W::Br(0),
                    W::End,
                    W::End,
                    Get(1),
                    W::RefCastNonNull(ARRAY_HEAP),
                    W::StructNew(string),
                ]);
                return Ok(vec![
                    PAYLOAD,
                    ValType::I32,
                    ValType::Ref(wasm_encoder::RefType::EXTERNREF),
                ]);
            }
            Self::Get => field(class, formatters::RESOLVER_FIELDS, 0, c),
            Self::With(array) => return with_fields(array, class, l, c),
            Self::Position(raw) => return positional(raw, class, l, c),
            Self::Best => return best(l, c),
            Self::Adapter(query) => {
                if query {
                    require_nonnull(1, "parseType", l, c)
                }
                c.extend([
                    Get(0),
                    if query { Get(1) } else { NIL },
                    W::StructNew(l.builtin_instance(FormatAdapter.builtin())),
                ]);
            }
            Self::Print => {
                require_nonnull(1, "obj", l, c);
                require_nonnull(2, "toAppendTo", l, c);
                require_nonnull(3, "pos", l, c);
                let accessor = l.classes.load_builtin(ACCESS);
                c.push(Get(1));
                l.type_test(accessor, c);
                c.extend([W::I32Eqz, W::If(EMPTY)]);
                throw_message(
                    Builtin::IllegalArgumentException,
                    concat::word("Format target must implement TemporalAccessor", l),
                    l,
                    c,
                );
                c.extend([W::End, Get(2)]);
                field(class, 0, 0, c);
                c.extend([
                    Get(1),
                    Call(virtual_call(Formatter.builtin(), "format", FORMAT, l)?),
                    Call(virtual_call(
                        Builtin::StringBuffer,
                        "append",
                        "(Ljava/lang/String;)Ljava/lang/StringBuffer;",
                        l,
                    )?),
                ]);
            }
            Self::Read(positioned) => {
                require_nonnull(1, "text", l, c);
                if positioned {
                    require_nonnull(2, "position", l, c);
                }
                exceptions::open_catch(c);
                field(class, 0, 0, c);
                c.push(Get(1));
                if positioned {
                    c.push(Get(2));
                }
                let descriptor = if positioned { PARSE_POS } else { PARSE };
                c.extend([Call(virtual_call(Formatter.builtin(), "parse", descriptor, l)?), Set(3)]);
                field(class, 1, 0, c);
                c.extend([
                    Tee(4),
                    W::RefIsNull,
                    W::If(OBJ),
                    Get(3),
                    W::Else,
                    Get(4),
                    Get(3),
                    Call(virtual_call(QUERY, "queryFrom", FROM, l)?),
                    W::End,
                    W::Return,
                ]);
                exceptions::close_catch(c);
                check_runtime(4, l, c);
                if !positioned {
                    // Format.parseObject(String) must consume the entire input and
                    // preserve the formatter diagnostic and failure position.
                    let (failure, init) = collections::constructor(
                        class, Builtin::Text(text::Class::ParseException), "(Ljava/lang/String;I)V", l,
                    )?;
                    let parse = Builtin::DateTimeParseException;
                    c.extend([
                        W::StructNewDefault(failure), Tee(3),
                        Get(4), Call(virtual_call(Builtin::Throwable, "getMessage", GET_ID, l)?),
                        Get(4), W::RefTestNonNull(HeapType::Concrete(l.classes.load_builtin(parse))),
                        W::If(BlockType::Result(ValType::I32)),
                        Get(4), Call(virtual_call(parse, "getErrorIndex", "()I", l)?),
                        W::Else, Int(0), W::End,
                        Call(init),
                        Get(3), Get(4),
                        Call(virtual_call(Builtin::Throwable, "initCause", "(Ljava/lang/Throwable;)Ljava/lang/Throwable;", l)?),
                        W::Throw(TAG),
                    ]);
                    return Ok(vec![PAYLOAD; 3]);
                }
                c.extend([
                    Get(2),
                    Call(virtual_call(POSITION, "getErrorIndex", "()I", l)?),
                    Int(0),
                    W::I32LtS,
                    W::If(EMPTY),
                    Get(2),
                    Int(0),
                    Call(virtual_call(POSITION, "setErrorIndex", "(I)V", l)?),
                    W::End,
                    NIL,
                ]);
                return Ok(vec![PAYLOAD; 2]);
            }
        }
        Ok(vec![])
    }
}

fn check_runtime<R: Read + Seek>(temp: u32, l: &mut Linker<R>, c: &mut Code) {
    c.extend([
        Tee(temp),
        W::RefTestNonNull(HeapType::Concrete(
            l.classes.load_builtin(Builtin::RuntimeException),
        )),
        W::I32Eqz,
        W::If(EMPTY),
        Get(temp),
        W::Throw(TAG),
        W::End,
    ]);
}
fn best<R: Read + Seek>(l: &mut Linker<R>, c: &mut Code) -> Result<Vec<ValType>> {
    require_nonnull(1, "text", l, c);
    require_nonnull(2, "queries", l, c);
    l.classes.load("[Ljava/time/temporal/TemporalQuery;")?;
    let array = l.classes.reference_array().expect("reference array storage");
    c.extend([
        Get(2),
        cast(array),
        W::ArrayLen,
        Int(2),
        W::I32LtU,
        W::If(EMPTY),
    ]);
    throw_message(
        Builtin::IllegalArgumentException,
        concat::word("At least two queries must be specified", l),
        l,
        c,
    );
    c.extend([
        W::End,
        Get(0),
        Get(1),
        Call(virtual_call(Formatter.builtin(), "parse", PARSE, l)?),
        Set(3),
        W::Block(EMPTY),
        W::Loop(EMPTY),
        Get(4),
        Get(2),
        cast(array),
        W::ArrayLen,
        W::I32GeU,
        W::BrIf(1),
        W::Block(EMPTY),
    ]);
    exceptions::open_catch(c);
    c.extend([
        Get(2),
        cast(array),
        Get(4),
        W::ArrayGet(array),
        Tee(5),
        W::RefIsNull,
        W::BrIf(2),
        Get(5),
        Get(3),
        Call(virtual_call(QUERY, "queryFrom", FROM, l)?),
        Tee(5),
        W::RefIsNull,
        W::If(EMPTY),
        NIL,
        W::Return,
        W::End,
        Get(5),
    ]);
    let accessor = l.classes.load_builtin(ACCESS);
    l.type_test(accessor, c);
    c.extend([W::If(EMPTY), Get(5), W::Return, W::End, W::Br(2)]);
    exceptions::close_catch(c);
    check_runtime(5, l, c);
    c.extend([
        W::End,
        Get(4),
        Int(1),
        W::I32Add,
        Set(4),
        W::Br(0),
        W::End,
        W::End,
    ]);
    temporal::string_from_sequence(1, l, c)?;
    c.push(Set(1));
    temporal::throw_parse_error(
        l.exception(Builtin::DateTimeParseException),
        Call(concat::word(
            "Unable to convert parsed text using any of the specified queries",
            l,
        )),
        Get(1),
        Int(0),
        NIL,
        c,
    );
    Ok(vec![PAYLOAD, ValType::I32, PAYLOAD])
}
fn locale<R: Read + Seek>(class: u32, l: &mut Linker<R>, c: &mut Code) {
    formatters::locale(class, l, c);
    c.push(W::RefCastNonNull(HeapType::Abstract {
        shared: false,
        ty: wasm_encoder::AbstractHeapType::Struct,
    }));
}
fn positional<R: Read + Seek>(
    raw: bool,
    class: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    require_nonnull(1, "text", l, c);
    require_nonnull(2, "position", l, c);
    temporal::string_from_sequence(1, l, c)?;
    c.push(Set(1));
    let string = l.runtime_string();
    c.extend([W::Block(EMPTY), W::Loop(EMPTY)]);
    field(string, 0, 1, c);
    c.push(W::RefCastNonNull(ARRAY_HEAP));
    formatters::parse_input(0, None, l, c)?;
    c.push(Int(l.classes.target_release().into()));
    locale(class, l, c);
    c.extend([
        Get(2),
        Call(virtual_call(POSITION, "getIndex", "()I", l)?),
        Int(raw.into()),
        Get(5),
        Get(6),
        Call(l.import(Import::ZonedParsePosition)),
        Set(7),
        Set(3),
        Set(4),
        Set(5),
        Get(7),
        Int(0),
        W::I32LtS,
        W::BrIf(1),
    ]);
    if !raw {
        c.push(W::Block(EMPTY));
        exceptions::open_catch(c);
    }
    fields::base_day(class, 0, 7, l, c)?;
    c.push(Set(6));
    if !raw {
        c.push(W::Br(2));
        parsed::close_parse_catch(1, 4, 8, l, c)?;
        c.push(W::End);
    }
    c.extend([
        W::Br(0),
        W::End,
        W::End,
        Get(3),
        Int(i32::MIN),
        W::I32Eq,
        W::If(EMPTY),
    ]);
    c.extend(exceptions::throw_new(
        l.exception(Builtin::IndexOutOfBoundsException),
    ));
    c.extend([
        W::End,
        Get(3),
        Int(0),
        W::I32LtS,
        W::If(EMPTY),
        Get(2),
        Get(3),
        Int(-1),
        W::I32Xor,
        Tee(3),
        Call(virtual_call(POSITION, "setErrorIndex", "(I)V", l)?),
    ]);
    if raw {
        c.extend([NIL, W::Return])
    } else {
        temporal::throw_parse_error(
            l.exception(Builtin::DateTimeParseException),
            Call(concat::word("Text could not be parsed", l)),
            Get(1),
            Get(3),
            NIL,
            c,
        );
    }
    c.extend([
        W::End,
        Get(2),
        Get(3),
        Call(virtual_call(POSITION, "setIndex", "(I)V", l)?),
        Get(5),
        Get(4),
        W::RefIsNull,
        W::If(OBJ),
        NIL,
        W::Else,
        Get(4),
        W::StructNew(string),
        Call(static_call(
            class,
            ZoneId.builtin(),
            "of",
            "(Ljava/lang/String;)Ljava/time/ZoneId;",
            l,
        )?),
        W::End,
        NIL,
    ]);
    parsed::parsed_calendar(5, 3, (!raw).then_some(class), l, c);
    c.extend([NIL, W::StructNew(l.builtin_instance(Parsed.builtin()))]);
    Ok(vec![
        ValType::I32,
        PAYLOAD,
        ValType::Ref(wasm_encoder::RefType::EXTERNREF),
        ValType::I64,
        ValType::I32,
        PAYLOAD,
    ])
}

fn with_fields<R: Read + Seek>(
    array: bool,
    class: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let set = Builtin::Collections(Coll::HashSet);
    let (ty, init) = collections::constructor(class, set, "()V", l)?;
    // TemporalField[] and Set.toArray() need not have the same concrete
    // WasmGC array type. Read both through their shared reference storage.
    l.classes.load("[Ljava/lang/Object;")?;
    let objects = l.classes.reference_array().expect("reference array storage");
    let chrono = l.classes.load_builtin(Builtin::ChronoField);
    c.extend([
        Get(1),
        W::RefIsNull,
        W::If(EMPTY),
        W::I64Const(-1),
        Set(4),
        W::Else,
    ]);
    if !array {
        c.extend([
            Get(1),
            Call(virtual_call(
                Builtin::Collections(Coll::Set),
                "toArray",
                "()[Ljava/lang/Object;",
                l,
            )?),
            Set(1),
        ])
    }
    c.extend([
        W::StructNewDefault(ty),
        Tee(2),
        Call(init),
        W::Block(EMPTY),
        W::Loop(EMPTY),
        Get(3),
        Get(1),
        cast(objects),
        W::ArrayLen,
        W::I32GeU,
        W::BrIf(1),
        Get(2),
        Get(1),
        cast(objects),
        Get(3),
        W::ArrayGet(objects),
        Tee(5),
        Call(virtual_call(set, "add", "(Ljava/lang/Object;)Z", l)?),
        W::Drop,
        Get(5),
        W::RefTestNonNull(HeapType::Concrete(chrono)),
        W::If(EMPTY),
        Get(4),
        W::I64Const(1),
    ]);
    field(chrono, 1, 5, c);
    c.extend([
        W::I64ExtendI32U,
        W::I64Shl,
        W::I64Or,
        Set(4),
        W::End,
        Get(3),
        Int(1),
        W::I32Add,
        Set(3),
        W::Br(0),
        W::End,
        W::End,
        Get(2),
        Call(static_call(
            class,
            Builtin::Collections(Coll::Collections),
            "unmodifiableSet",
            "(Ljava/util/Set;)Ljava/util/Set;",
            l,
        )?),
        Set(2),
        W::End,
    ]);
    field(class, STYLE, 0, c);
    field(class, STYLE, 0, c);
    field(class, formatters::PROGRAM, 0, c);
    locale(class, l, c);
    c.extend([
        Int(l.classes.target_release().into()),
        Get(4),
        Call(l.import(Import::ZonedResolverFields)),
    ]);
    for slot in 2..formatters::RESOLVER_FIELDS {
        field(class, slot, 0, c)
    }
    c.extend([Get(2), W::StructNew(class)]);
    Ok(vec![PAYLOAD, ValType::I32, ValType::I64, PAYLOAD])
}
