mod parse;
mod settings;

use super::*;
use wasm_encoder::AbstractHeapType;

pub(in crate::wasm::bytecode) const CALENDAR: u32 = 0;
pub(in crate::wasm::bytecode) const NUMBER: u32 = 1;
pub(super) const DATE_FIELDS: &[ValType] = &[PAYLOAD, PAYLOAD];
const PROGRAM: u32 = 2;
const PATTERN: u32 = 3;
const CENTURY_START: u32 = 4;
const CENTURY_YEAR: u32 = 5;
const SYMBOLS: u32 = 6;
const LOCATION: u32 = 7;
pub(super) const FIELDS: &[ValType] = &[
    EXTERN,
    PAYLOAD,
    ValType::I64,
    ValType::I32,
    PAYLOAD,
    PAYLOAD,
];
const BUFFER: &str =
    "(Ljava/util/Date;Ljava/lang/StringBuffer;Ljava/text/FieldPosition;)Ljava/lang/StringBuffer;";
const STRING_ARG: &str = "(Ljava/lang/String;)V";
const CALENDAR_TYPE: Builtin = Builtin::Calendar(super::super::calendar::Class::Calendar);
const CALENDAR_GET: &str = "()Ljava/util/Calendar;";
const CALENDAR_LOCALE: &str = "(Ljava/util/Locale;)Ljava/util/Calendar;";
const CALENDAR_SET: &str = "(Ljava/util/Calendar;)V";
const ZONE_GET: &str = "()Ljava/util/TimeZone;";
const ZONE_SET: &str = "(Ljava/util/TimeZone;)V";
const WITH_POSITION: &str = "(Ljava/lang/String;Ljava/text/ParsePosition;)Ljava/util/Date;";
pub(in crate::wasm::bytecode) const ONE_PARSE: &str = "(Ljava/lang/String;)Ljava/util/Date;";

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Factory(Style, u32, bool),
    Base,
    Abstract,
    Init(u32),
    InitSymbols,
    Number(bool),
    Symbols(bool),
    LocalPattern(bool),
    Describe,
    Equal(bool),
    Hash(bool),
    Apply,
    Pattern,
    DateOne,
    FormatObject,
    Render,
    CalendarGet,
    CalendarSet,
    TimeZone(bool),
    Lenient(bool),
    ParseOne,
    ParsePosition,
    ParseObject,
    Century(bool),
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (DateFormat, "getInstance", "()Ljava/text/DateFormat;") => Self::Factory(Style::Short,0,false),
        (DateFormat, "getDateInstance", "()Ljava/text/DateFormat;") => Self::Factory(Style::Date,0,false),
        (DateFormat, "getTimeInstance", "()Ljava/text/DateFormat;") => Self::Factory(Style::Time,0,false),
        (DateFormat, "getDateTimeInstance", "()Ljava/text/DateFormat;") => Self::Factory(Style::Both,0,false),
        (DateFormat, "getDateInstance", "(I)Ljava/text/DateFormat;" | "(ILjava/util/Locale;)Ljava/text/DateFormat;") => Self::Factory(Style::Date,1,descriptor.starts_with("(IL")),
        (DateFormat, "getTimeInstance", "(I)Ljava/text/DateFormat;" | "(ILjava/util/Locale;)Ljava/text/DateFormat;") => Self::Factory(Style::Time,1,descriptor.starts_with("(IL")),
        (DateFormat, "getDateTimeInstance", "(II)Ljava/text/DateFormat;" | "(IILjava/util/Locale;)Ljava/text/DateFormat;") => Self::Factory(Style::Both,2,descriptor.starts_with("(IIL")),
        (DateFormat, "<init>", "()V") => Self::Base,
        (DateFormat, "format", "(Ljava/util/Date;)Ljava/lang/String;") => Self::DateOne,
        (DateFormat, "format", FORMAT_BUFFER) => Self::FormatObject,
        (DateFormat, "format", BUFFER) => Self::Abstract,
        (DateFormat, "getNumberFormat", "()Ljava/text/NumberFormat;") => Self::Number(false),
        (DateFormat, "setNumberFormat", "(Ljava/text/NumberFormat;)V") => Self::Number(true),
        (DateFormat | SimpleDateFormat, "equals", "(Ljava/lang/Object;)Z") => Self::Equal(class==SimpleDateFormat),
        (DateFormat | SimpleDateFormat, "hashCode", "()I") => Self::Hash(class==SimpleDateFormat),
        (SimpleDateFormat, "<init>", "(Ljava/lang/String;Ljava/text/DateFormatSymbols;)V") => Self::InitSymbols,
        (SimpleDateFormat, "getDateFormatSymbols", "()Ljava/text/DateFormatSymbols;") => Self::Symbols(false),
        (SimpleDateFormat, "setDateFormatSymbols", "(Ljava/text/DateFormatSymbols;)V") => Self::Symbols(true),
        (SimpleDateFormat, "applyLocalizedPattern", STRING_ARG) => Self::LocalPattern(true),
        (SimpleDateFormat, "toLocalizedPattern", STRING) => Self::LocalPattern(false),
        (SimpleDateFormat, "toString", STRING) => Self::Describe,
        (DateFormat, "getCalendar", CALENDAR_GET) => Self::CalendarGet,
        (DateFormat, "setCalendar", CALENDAR_SET) => Self::CalendarSet,
        (DateFormat, "getTimeZone", ZONE_GET) => Self::TimeZone(false),
        (DateFormat, "setTimeZone", ZONE_SET) => Self::TimeZone(true),
        (DateFormat, "isLenient", "()Z") => Self::Lenient(false),
        (DateFormat, "setLenient", "(Z)V") => Self::Lenient(true),
        (DateFormat, "parse", ONE_PARSE) => Self::ParseOne,
        (DateFormat, "parse", WITH_POSITION) => Self::Abstract,
        (DateFormat, "parseObject", PARSE_OBJECT) => Self::ParseObject,
        (SimpleDateFormat, "<init>", "()V") => Self::Init(0),
        (SimpleDateFormat, "<init>", STRING_ARG) => Self::Init(1),
        (SimpleDateFormat, "<init>", "(Ljava/lang/String;Ljava/util/Locale;)V") => Self::Init(2),
        (SimpleDateFormat, "applyPattern", STRING_ARG) => Self::Apply,
        (SimpleDateFormat, "toPattern", STRING) => Self::Pattern,
        (SimpleDateFormat, "format", BUFFER) => Self::Render,
        (SimpleDateFormat, "parse", WITH_POSITION) => Self::ParsePosition,
        (SimpleDateFormat, "get2DigitYearStart", "()Ljava/util/Date;") => Self::Century(false),
        (SimpleDateFormat, "set2DigitYearStart", "(Ljava/util/Date;)V") => Self::Century(true),
    }

    pub(super) fn access(self) -> u16 {
        match self {
            Self::Factory(..) => PUBLIC | STATIC | FINAL,
            Self::Base => PROTECTED,
            Self::Abstract => PUBLIC | ABSTRACT,
            Self::DateOne | Self::FormatObject => PUBLIC | FINAL,
            _ => PUBLIC,
        }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        Ok(match self {
            Self::Factory(style, args, locale) => {
                factory(class, style, args, locale, linker, code)?
            }
            Self::Base => Vec::new(),
            Self::Abstract => {
                code.push(W::Unreachable);
                Vec::new()
            }
            Self::Number(set) => {
                if set {
                    put(class, 0, NUMBER, W::LocalGet(1), code);
                } else {
                    read(class, 0, NUMBER, code);
                }
                vec![]
            }
            Self::InitSymbols => {
                nonnull(2, linker, code);
                let locals = compile(class, 2, false, true, linker, code)?;
                settings::symbols(class, 2, linker, code);
                locals
            }
            Self::Symbols(true) => {
                nonnull(1, linker, code);
                settings::symbols(class, 1, linker, code);
                vec![]
            }
            Self::Symbols(false) => {
                read(class, 0, SYMBOLS, code);
                code.push(W::Call(linker.object_clone()));
                vec![]
            }
            Self::LocalPattern(set) => settings::translate(class, set, linker, code)?,
            Self::Describe => settings::describe(class, linker, code)?,
            Self::Equal(simple) => settings::equals(class, simple, linker, code)?,
            Self::Hash(simple) => {
                read(class, 0, if simple { PATTERN } else { NUMBER }, code);
                code.push(W::Call(virtual_call(
                    if simple {
                        Builtin::String
                    } else {
                        NumberFormat.builtin()
                    },
                    "hashCode",
                    "()I",
                    linker,
                )?));
                vec![]
            }
            Self::Init(params) => compile(class, params, false, false, linker, code)?,
            Self::Apply => compile(class, 1, true, false, linker, code)?,
            Self::Pattern => {
                read(class, 0, PATTERN, code);
                Vec::new()
            }
            Self::DateOne => render_one(class, linker, code)?,
            Self::FormatObject => render_object(linker, code)?,
            Self::Render => render(class, linker, code)?,
            Self::ParseOne => parse::one(class, linker, code)?,
            Self::ParsePosition => parse::position(class, linker, code)?,
            Self::ParseObject => parse::object(linker, code)?,
            Self::Century(set) => parse::century(class, set, linker, code)?,
            Self::CalendarGet => {
                read(
                    linker.classes.load_builtin(DateFormat.builtin()),
                    0,
                    CALENDAR,
                    code,
                );
                vec![]
            }
            Self::CalendarSet => {
                put(
                    linker.classes.load_builtin(DateFormat.builtin()),
                    0,
                    CALENDAR,
                    W::LocalGet(1),
                    code,
                );
                vec![]
            }
            Self::TimeZone(set) => delegate_calendar(
                if set { "setTimeZone" } else { "getTimeZone" },
                if set { ZONE_SET } else { ZONE_GET },
                set,
                linker,
                code,
            )?,
            Self::Lenient(set) => delegate_calendar(
                if set { "setLenient" } else { "isLenient" },
                if set { "(Z)V" } else { "()Z" },
                set,
                linker,
                code,
            )?,
        })
    }
}

fn delegate_calendar<R: Read + Seek>(
    name: &str,
    descriptor: &str,
    set: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let base = linker.classes.load_builtin(DateFormat.builtin());
    let calendar = 1 + u32::from(set);
    read(base, 0, CALENDAR, code);
    code.push(W::LocalSet(calendar));
    nonnull(calendar, linker, code);
    code.push(W::LocalGet(calendar));
    if set {
        code.push(W::LocalGet(1));
    }
    code.push(W::Call(virtual_call(
        CALENDAR_TYPE,
        name,
        descriptor,
        linker,
    )?));
    Ok(vec![PAYLOAD])
}

fn compile<R: Read + Seek>(
    class: u32,
    params: u32,
    apply: bool,
    custom: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let (program, error, actual) = (params + 1, params + 2, params + 3);
    let string = linker.runtime_string();
    let chars = linker.classes.load("[C")?;
    if params == 0 {
        code.extend([W::I32Const(0), W::ArrayNewDefault(chars)]);
    } else {
        nonnull(1, linker, code);
        code.extend(standard::text(1, string, chars));
    }
    if params == 2 && !custom {
        nonnull(2, linker, code);
        code.extend([
            W::LocalGet(2),
            W::RefCastNonNull(HeapType::Abstract {
                shared: false,
                ty: AbstractHeapType::Struct,
            }),
        ]);
    } else {
        code.push(W::RefNull(HeapType::Abstract {
            shared: false,
            ty: AbstractHeapType::Struct,
        }));
    }
    if apply {
        read(class, 0, PROGRAM, code);
    } else {
        code.push(W::RefNull(HeapType::Abstract {
            shared: false,
            ty: AbstractHeapType::Extern,
        }));
    }
    code.extend([
        W::I32Const(i32::from(linker.classes.target_release())),
        W::I32Const(i32::from(params == 0)),
        W::Call(linker.import(Import::DatePattern)),
        W::LocalSet(actual),
        W::LocalSet(error),
        W::LocalSet(program),
        W::LocalGet(error),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(error),
        cast(chars),
        W::StructNew(string),
        W::LocalSet(error),
    ]);
    throw_message(
        Builtin::IllegalArgumentException,
        W::LocalGet(error),
        linker,
        code,
    );
    code.push(W::End);
    put(class, 0, PROGRAM, W::LocalGet(program), code);
    code.extend([
        W::LocalGet(0),
        cast(class),
        W::LocalGet(actual),
        cast(chars),
        W::StructNew(string),
        write(class, PATTERN),
    ]);
    if !apply {
        let base = linker.classes.load_builtin(DateFormat.builtin());
        let factory = MethodRef {
            class: CALENDAR_TYPE.name().into(),
            name: "getInstance".into(),
            descriptor: if params == 2 && !custom {
                CALENDAR_LOCALE
            } else {
                CALENDAR_GET
            }
            .into(),
        };
        code.extend([W::LocalGet(0), cast(base)]);
        if params == 2 && !custom {
            code.push(W::LocalGet(2));
        }
        code.extend([
            W::Call(linker.call(class, &factory, false)?),
            write(base, CALENDAR),
        ]);
        if params == 2 && !custom {
            put(class, 0, LOCATION, W::LocalGet(2), code);
        } else if !custom {
            put(class, 0, LOCATION, W::Call(linker.format_locale()), code);
        }
        code.extend([W::LocalGet(0), cast(base)]);
        defaults(
            class,
            if params == 2 && !custom {
                Some(2)
            } else {
                None
            },
            true,
            linker,
            code,
        )?;
        code.push(write(base, NUMBER));
        if !custom {
            code.extend([W::LocalGet(0), cast(class)]);
            defaults(
                class,
                if params == 2 { Some(2) } else { None },
                false,
                linker,
                code,
            )?;
            code.push(write(class, SYMBOLS));
        }
        put(class, 0, CENTURY_YEAR, W::I32Const(i32::MIN), code);
    }
    Ok(vec![EXTERN, PAYLOAD, PAYLOAD])
}

fn render_one<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let buffer = linker.builtin_instance(Builtin::StringBuffer);
    let position = linker.builtin_instance(FieldPosition.builtin());
    let init = constructor(class, Builtin::StringBuffer, buffer, "()V", linker)?;
    let render = virtual_call(DateFormat.builtin(), "format", BUFFER, linker)?;
    let to_string = virtual_call(Builtin::StringBuffer, "toString", STRING, linker)?;
    code.extend([
        W::StructNewDefault(buffer),
        W::LocalTee(2),
        W::Call(init),
        W::LocalGet(0),
        W::LocalGet(1),
        W::LocalGet(2),
        W::StructNewDefault(position),
        W::Call(render),
        W::Call(to_string),
    ]);
    Ok(vec![PAYLOAD])
}

fn render_object<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let date = linker.builtin_instance(Builtin::Date);
    let number = linker.classes.load_builtin(Builtin::Number);
    code.extend([
        W::LocalGet(1),
        W::RefTestNonNull(HeapType::Concrete(date)),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(1),
        W::RefTestNonNull(HeapType::Concrete(number)),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    let message = concat::word("Cannot format given Object as a Date", linker);
    throw_message(
        Builtin::IllegalArgumentException,
        W::Call(message),
        linker,
        code,
    );
    let epoch = virtual_call(Builtin::Number, "longValue", "()J", linker)?;
    code.extend([
        W::End,
        W::LocalGet(1),
        W::Call(epoch),
        crate::wasm::bytecode::date::EMPTY_PENDING,
        W::StructNew(date),
        W::LocalSet(1),
        W::End,
    ]);
    code.extend((0..4).map(W::LocalGet));
    code.push(W::Call(virtual_call(
        DateFormat.builtin(),
        "format",
        BUFFER,
        linker,
    )?));
    Ok(Vec::new())
}

fn render<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const ORIGINAL: u32 = 4;
    const BEGIN: u32 = 5;
    const END: u32 = 6;
    const TEXT: u32 = 7;
    const CALENDAR_REF: u32 = 8;
    const ZONE_REF: u32 = 9;
    const FAILURE: u32 = 10;
    let position = linker.builtin_instance(FieldPosition.builtin());
    let chars = linker.classes.load("[C")?;
    let string = linker.runtime_string();
    let length = virtual_call(Builtin::StringBuffer, "length", "()I", linker)?;
    let append = virtual_call(
        Builtin::StringBuffer,
        "append",
        "(Ljava/lang/String;)Ljava/lang/StringBuffer;",
        linker,
    )?;
    for parameter in [1, 3, 2] {
        nonnull(parameter, linker, code);
    }
    let base = linker.classes.load_builtin(DateFormat.builtin());
    read(base, 0, CALENDAR, code);
    code.push(W::LocalSet(CALENDAR_REF));
    nonnull(CALENDAR_REF, linker, code);
    code.extend([
        W::LocalGet(CALENDAR_REF),
        W::LocalGet(1),
        W::Call(virtual_call(
            CALENDAR_TYPE,
            "setTime",
            "(Ljava/util/Date;)V",
            linker,
        )?),
        W::LocalGet(CALENDAR_REF),
        W::Call(virtual_call(
            CALENDAR_TYPE,
            "getTimeZone",
            ZONE_GET,
            linker,
        )?),
        W::LocalSet(ZONE_REF),
    ]);
    nonnull(ZONE_REF, linker, code);
    code.extend([W::LocalGet(2), W::Call(length), W::LocalSet(ORIGINAL)]);
    read(class, 0, PROGRAM, code);
    code.extend([W::RefAsNonNull, W::I32Const(0), W::ArrayNewDefault(chars)]);
    let get_time = virtual_call(Builtin::Date, "getTime", "()J", linker)?;
    code.extend([W::LocalGet(1), W::Call(get_time)]);
    read(position, 3, 0, code);
    super::super::legacy_time_zone::handle(ZONE_REF, linker, code);
    code.extend([]);
    attributed::collector(linker, code);
    code.extend([
        W::Call(linker.import(Import::DateFields)),
        W::LocalSet(FAILURE),
        W::LocalSet(END),
        W::LocalSet(BEGIN),
        W::LocalSet(TEXT),
        W::LocalGet(END),
        W::If(BlockType::Empty),
    ]);
    for index in [BEGIN, END] {
        code.extend([
            W::LocalGet(index),
            W::LocalGet(ORIGINAL),
            W::I32Add,
            W::LocalSet(index),
        ]);
    }
    code.push(W::End);
    put(position, 3, 1, W::LocalGet(BEGIN), code);
    put(position, 3, 2, W::LocalGet(END), code);
    code.extend([
        W::LocalGet(2),
        W::LocalGet(TEXT),
        cast(chars),
        W::StructNew(string),
        W::Call(append),
        // Keep any prefix already formatted, including its FieldPosition.
        W::LocalGet(FAILURE),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(FAILURE),
        cast(chars),
        W::StructNew(string),
        W::LocalSet(FAILURE),
    ]);
    throw_message(
        Builtin::ArrayIndexOutOfBoundsException,
        W::LocalGet(FAILURE),
        linker,
        code,
    );
    code.push(W::End);
    Ok(vec![
        ValType::I32,
        ValType::I32,
        ValType::I32,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
    ])
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Style {
    Date,
    Time,
    Both,
    Short,
}

fn factory<R: Read + Seek>(
    class: u32,
    style: Style,
    args: u32,
    explicit: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let locale = args;
    let result = locale + 1;
    let concrete = linker.builtin_instance(SimpleDateFormat.builtin());
    let init = constructor(
        class,
        SimpleDateFormat.builtin(),
        concrete,
        "(Ljava/lang/String;Ljava/util/Locale;)V",
        linker,
    )?;
    // The JDK checks time before date for the two-style overload.
    for param in (0..args).rev() {
        let time = param == 1 || matches!(style, Style::Time);
        code.extend([
            W::LocalGet(param),
            W::I32Const(3),
            W::I32GtU,
            W::If(BlockType::Empty),
            W::Call(concat::word(
                if time {
                    "Illegal time style "
                } else {
                    "Illegal date style "
                },
                linker,
            )),
            W::LocalGet(param),
            W::Call(crate::wasm::bytecode::instant::static_call(
                class,
                Builtin::String,
                "valueOf",
                "(I)Ljava/lang/String;",
                linker,
            )?),
            W::Call(linker.concatenate_strings(2)),
            W::LocalSet(result),
        ]);
        throw_message(
            Builtin::IllegalArgumentException,
            W::LocalGet(result),
            linker,
            code,
        );
        code.push(W::End);
    }
    if explicit {
        nonnull(locale, linker, code);
    } else {
        code.extend([W::Call(linker.format_locale()), W::LocalSet(locale)]);
    }
    let chars = linker.classes.load("[C")?;
    code.extend([
        W::StructNewDefault(concrete),
        W::LocalTee(result),
        W::I32Const(0),
        W::ArrayNewDefault(chars),
        W::LocalGet(locale),
        W::RefCastNonNull(HeapType::Abstract {
            shared: false,
            ty: AbstractHeapType::Struct,
        }),
        W::I32Const(i32::from(linker.classes.target_release())),
    ]);
    // DateStyleData stores date, time, then date/time combinations in row-major order.
    let argument = |index| {
        if args == 0 {
            W::I32Const(2)
        } else {
            W::LocalGet(index)
        }
    };
    match style {
        Style::Date => code.push(argument(0)),
        Style::Time => code.extend([W::I32Const(4), argument(0), W::I32Add]),
        Style::Both => code.extend([
            W::I32Const(8),
            argument(0),
            W::I32Const(4),
            W::I32Mul,
            W::I32Add,
            argument(1),
            W::I32Add,
        ]),
        Style::Short => code.push(W::I32Const(23)),
    }
    code.extend([
        W::Call(linker.import(Import::DateStyle)),
        W::StructNew(linker.runtime_string()),
        W::LocalGet(locale),
        W::Call(init),
        W::LocalGet(result),
    ]);
    Ok(vec![PAYLOAD; if explicit { 1 } else { 2 }])
}

pub(in crate::wasm::bytecode::text) fn defaults<R: Read + Seek>(
    class: u32,
    locale: Option<u32>,
    number: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let (owner, name, descriptor) = if number {
        (
            NumberFormat,
            "getIntegerInstance",
            "(Ljava/util/Locale;)Ljava/text/NumberFormat;",
        )
    } else {
        (
            DateSymbols,
            "getInstance",
            "(Ljava/util/Locale;)Ljava/text/DateFormatSymbols;",
        )
    };
    code.push(if let Some(local) = locale {
        W::LocalGet(local)
    } else {
        W::Call(linker.format_locale())
    });
    code.push(W::Call(crate::wasm::bytecode::instant::static_call(
        class,
        owner.builtin(),
        name,
        descriptor,
        linker,
    )?));
    Ok(())
}
