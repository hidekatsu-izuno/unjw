//! Java's immutable week definitions and their canonical WasmGC instances.

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, Instruction as W, ValType};

use crate::{
    java::classfile::{PRIVATE, PUBLIC, STATIC},
    wasm::{
        archive_runtime::{Import, chrono::week::Field},
        bytecode::{
            Body, Value, collections,
            concat::word,
            documents::{cast, field},
            exceptions::{self, Builtin, PAYLOAD},
            instant::static_call,
            link::Linker,
            local_date,
        },
    },
};

use super::{week_field, week_unit};
use Builtin::WeekFields;
type Class = Builtin;
pub(super) const DOW: Builtin = Builtin::LocalDate(local_date::Class::DayOfWeek);
const LOCALE: Builtin = Builtin::Collections(collections::Class::Locale);
pub(super) const DAY: u32 = 0;
pub(super) const MINIMUM: u32 = 1;
pub(super) const COMPUTED: u32 = 2;
const COMPUTED_DESC: &str = "()Ljava/time/temporal/TemporalField;";
const DOW_DESC: &str = "()Ljava/time/DayOfWeek;";
const FACTORY: &str = "(Ljava/time/DayOfWeek;I)Ljava/time/temporal/WeekFields;";

pub(in crate::wasm::bytecode) const CONSTANTS: &[&str] =
    &["ISO", "SUNDAY_START", "WEEK_BASED_YEARS"];
pub(in crate::wasm::bytecode) const FIELDS: &[ValType] = &[
    PAYLOAD,
    ValType::I32,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
];

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    FromLocale,
    Create,
    ReadResolve,
    Read(u32),
    Computed(Field),
    Equals,
    Hash,
    Text,
}

impl Method {
    runtime_methods! {
        [pub(in crate::wasm::bytecode) fn] class, name, descriptor => Self;
        (WeekFields, "of", "(Ljava/util/Locale;)Ljava/time/temporal/WeekFields;") => Self::FromLocale,
        (WeekFields, "of", FACTORY) => Self::Create,
        (WeekFields, "readResolve", "()Ljava/lang/Object;") => Self::ReadResolve,
        (WeekFields, "getFirstDayOfWeek", DOW_DESC) => Self::Read(DAY),
        (WeekFields, "getMinimalDaysInFirstWeek", "()I") => Self::Read(MINIMUM),
        (WeekFields, "dayOfWeek", COMPUTED_DESC) => Self::Computed(Field::Day),
        (WeekFields, "weekOfMonth", COMPUTED_DESC) => Self::Computed(Field::Month),
        (WeekFields, "weekOfYear", COMPUTED_DESC) => Self::Computed(Field::Year),
        (WeekFields, "weekOfWeekBasedYear", COMPUTED_DESC) => Self::Computed(Field::WeekBased),
        (WeekFields, "weekBasedYear", COMPUTED_DESC) => Self::Computed(Field::WeekBasedYear),
        (WeekFields, "equals", "(Ljava/lang/Object;)Z") => Self::Equals,
        (WeekFields, "hashCode", "()I") => Self::Hash,
        (WeekFields, "toString", "()Ljava/lang/String;") => Self::Text,
    }

    pub fn signatures(class: Class) -> impl Iterator<Item = (&'static str, &'static str)> {
        Self::operation_signatures(class)
    }

    pub fn access(self) -> u16 {
        if matches!(self, Self::ReadResolve) {
            return PRIVATE;
        }
        PUBLIC
            | if matches!(self, Self::FromLocale | Self::Create) {
                STATIC
            } else {
                0
            }
    }

    pub fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        let locals = match self {
            Self::FromLocale => {
                let locale = linker.classes.load_builtin(LOCALE);
                let release = linker.classes.target_release();
                let day = weekday(class, linker)?;
                let factory = static_call(class, WeekFields, "of", FACTORY, linker)?;
                require(0, Some("locale"), linker, &mut code);
                code.extend([
                    W::LocalGet(0),
                    cast(locale),
                    W::I32Const(i32::from(release)),
                    W::Call(linker.import(Import::LocaleWeek)),
                    W::LocalSet(1),
                    W::Call(day),
                    W::LocalGet(1),
                    W::Call(factory),
                ]);
                vec![ValType::I32]
            }
            Self::Create => canonical(class, linker, &mut code)?,
            Self::ReadResolve => {
                // Only the definition is serialized. Recover the canonical instance
                // with its transient computed fields through the usual factory.
                let invalid = linker.exception(Builtin::IoException(
                    exceptions::io::Class::InvalidObject,
                ));
                field(class, DAY, 0, &mut code);
                code.extend([W::RefIsNull, W::If(BlockType::Empty)]);
                let message = W::Call(word("firstDayOfWeek is null", linker));
                exceptions::throw_new_with_message(invalid, message, &mut code);
                code.push(W::End);
                field(class, MINIMUM, 0, &mut code);
                code.extend([
                    W::I32Const(1),
                    W::I32Sub,
                    W::I32Const(7),
                    W::I32GeU,
                    W::If(BlockType::Empty),
                ]);
                let message = W::Call(word("Minimal number of days is invalid", linker));
                exceptions::throw_new_with_message(invalid, message, &mut code);
                code.push(W::End);
                field(class, DAY, 0, &mut code);
                field(class, MINIMUM, 0, &mut code);
                code.push(W::Call(static_call(class, WeekFields, "of", FACTORY, linker)?));
                vec![]
            }
            Self::Read(slot) => {
                field(class, slot, 0, &mut code);
                vec![]
            }
            Self::Computed(kind) => {
                week_field::open(class, kind, linker, &mut code);
                vec![PAYLOAD]
            }
            Self::Hash => {
                hash(class, 0, linker, &mut code);
                vec![]
            }
            Self::Equals => {
                code.extend([
                    W::LocalGet(1),
                    W::RefTestNonNull(wasm_encoder::HeapType::Concrete(class)),
                    W::If(BlockType::Result(ValType::I32)),
                ]);
                hash(class, 0, linker, &mut code);
                hash(class, 1, linker, &mut code);
                code.extend([W::I32Eq, W::Else, W::I32Const(0), W::End]);
                vec![]
            }
            Self::Text => {
                let day = linker.classes.load_builtin(DOW);
                let decimal = static_call(
                    class,
                    Builtin::Wrapper(super::super::boxing::Primitive::Int),
                    "toString",
                    "(I)Ljava/lang/String;",
                    linker,
                )?;
                code.push(W::Call(word("WeekFields[", linker)));
                field(class, DAY, 0, &mut code);
                code.extend([
                    cast(day),
                    W::StructGet {
                        struct_type_index: day,
                        field_index: 0,
                    },
                ]);
                code.push(W::Call(word(",", linker)));
                field(class, MINIMUM, 0, &mut code);
                code.extend([
                    W::Call(decimal),
                    W::Call(word("]", linker)),
                    W::Call(linker.concatenate_strings(5)),
                ]);
                vec![]
            }
        };
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}

pub(in crate::wasm::bytecode) fn constant<R: Read + Seek>(
    class: u32,
    name: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    if name == "WEEK_BASED_YEARS" {
        week_unit::unit(false, linker, code);
        return Ok(());
    }
    let iso = name == "ISO";
    let day = weekday(class, linker)?;
    let day_class = linker.classes.load_builtin(DOW);
    code.extend([
        W::Call(linker.initialize(day_class)),
        W::I32Const(if iso { 1 } else { 7 }),
        W::Call(day),
        W::I32Const(if iso { 4 } else { 1 }),
    ]);
    if iso && linker.classes.target_release() <= 11 {
        empty_fields(code);
        code.push(W::StructNew(linker.builtin_instance(WeekFields)));
    } else {
        code.push(W::Call(static_call(
            class, WeekFields, "of", FACTORY, linker,
        )?));
    }
    Ok(())
}

fn weekday<R: Read + Seek>(class: u32, linker: &mut Linker<R>) -> Result<u32> {
    static_call(class, DOW, "of", "(I)Ljava/time/DayOfWeek;", linker)
}

fn canonical<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const KEY: u32 = 2;
    const EXISTING: u32 = 3;
    let day = linker.classes.load_builtin(DOW);
    let release = linker.classes.target_release();
    let null_message = match release {
        ..=11 => None,
        12..=17 => Some(
            "Cannot invoke \"java.time.DayOfWeek.toString()\" because \"<parameter1>\" is null",
        ),
        _ => Some(
            "Cannot invoke \"java.time.DayOfWeek.toString()\" because \"firstDayOfWeek\" is null",
        ),
    };
    require(0, null_message, linker, code);
    code.extend([
        W::LocalGet(1),
        W::I32Const(1),
        W::I32Sub,
        W::I32Const(7),
        W::I32GeU,
        W::If(BlockType::Empty),
    ]);
    let error = linker.exception(Builtin::IllegalArgumentException);
    let message = W::Call(word("Minimal number of days is invalid", linker));
    exceptions::throw_new_with_message(error, message, code);
    code.push(W::End);

    let array = linker.classes.load("[Ljava/time/temporal/WeekFields;")?;
    let cache = linker.builtin_global("java/time/temporal/WeekFields/cache", Value::Ref(array));
    linker.builtin_instance(WeekFields);
    code.extend([
        W::GlobalGet(cache),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::I32Const(50),
        W::ArrayNewDefault(array),
        W::GlobalSet(cache),
        W::End,
    ]);
    field(day, 1, 0, code);
    code.extend([
        W::I32Const(7),
        W::I32Mul,
        W::LocalGet(1),
        W::I32Add,
        W::LocalSet(KEY),
        W::GlobalGet(cache),
        cast(array),
        W::LocalGet(KEY),
        W::ArrayGet(array),
        W::LocalTee(EXISTING),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::GlobalGet(cache),
        cast(array),
        W::LocalGet(KEY),
        W::LocalGet(0),
        W::LocalGet(1),
    ]);
    empty_fields(code);
    code.extend([
        W::StructNew(class),
        W::LocalTee(EXISTING),
        W::ArraySet(array),
        W::End,
        W::LocalGet(EXISTING),
    ]);
    Ok(vec![ValType::I32, PAYLOAD])
}

fn empty_fields(code: &mut Vec<W<'static>>) {
    code.extend((COMPUTED..FIELDS.len() as u32).map(|_| W::RefNull(super::super::link::NULL_REF)));
}

fn hash<R: Read + Seek>(
    class: u32,
    index: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let day = linker.classes.load_builtin(DOW);
    field(class, DAY, index, code);
    code.extend([
        cast(day),
        W::StructGet {
            struct_type_index: day,
            field_index: 1,
        },
        W::I32Const(7),
        W::I32Mul,
    ]);
    field(class, MINIMUM, index, code);
    code.push(W::I32Add);
}

fn require<R: Read + Seek>(
    index: u32,
    message: Option<&str>,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.extend([W::LocalGet(index), W::RefIsNull, W::If(BlockType::Empty)]);
    let error = linker.exception(Builtin::NullPointerException);
    if let Some(message) = message {
        let message = W::Call(word(message, linker));
        exceptions::throw_new_with_message(error, message, code);
    } else {
        code.extend(exceptions::throw_new(error));
    }
    code.push(W::End);
}
