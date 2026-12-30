//! Canonical ISO currency values and their release-specific locale metadata.

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, Instruction as W, ValType};

use crate::{
    java::classfile::{MethodRef, PUBLIC, STATIC},
    wasm::{
        archive_runtime::Import,
        bytecode::{
            Body, Value, concat,
            documents::{cast, field, nonnull, virtual_call},
            exceptions::{self, Builtin, PAYLOAD},
            instant::static_call,
            link::{Linker, NULL_REF},
            standard,
        },
    },
};

use super::{Class, Class::Currency, locale};

const OWNER: Builtin = Builtin::Collections(Currency);
const LOCALE: Builtin = Builtin::Collections(Class::Locale);
const HASH_MAP: Builtin = Builtin::Collections(Class::HashMap);
const HASH_SET: Builtin = Builtin::Collections(Class::HashSet);
const INTEGER: Builtin = Builtin::Wrapper(super::super::boxing::Primitive::Int);
const STRING: &str = "()Ljava/lang/String;";
const CODE_LOOKUP: &str = "(Ljava/lang/String;)Ljava/util/Currency;";
const LOCALE_LOOKUP: &str = "(Ljava/util/Locale;)Ljava/util/Currency;";
const LOCALIZED: &str = "(Ljava/util/Locale;)Ljava/lang/String;";
const CODE: u32 = 0;
const NUMERIC: u32 = 1;
const FRACTION: u32 = 2;

pub(super) const FIELDS: &[ValType] = &[PAYLOAD, ValType::I32, ValType::I32];

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    FromCode,
    FromLocale,
    All(bool),
    Read(u32),
    NumericText,
    Text(bool, bool),
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (Currency, "getInstance", CODE_LOOKUP) => Self::FromCode,
        (Currency, "getInstance", LOCALE_LOOKUP) => Self::FromLocale,
        (Currency, "getAvailableCurrencies", "()Ljava/util/Set;") => Self::All(false),
        (Currency, "availableCurrencies", "()Ljava/util/stream/Stream;") => Self::All(true),
        (Currency, "getCurrencyCode" | "toString", STRING) => Self::Read(CODE),
        (Currency, "getNumericCode", "()I") => Self::Read(NUMERIC),
        (Currency, "getDefaultFractionDigits", "()I") => Self::Read(FRACTION),
        (Currency, "getNumericCodeAsString", STRING) => Self::NumericText,
        (Currency, "getSymbol" | "getDisplayName", STRING | LOCALIZED) =>
            Self::Text(name == "getDisplayName", descriptor == LOCALIZED),
    }

    pub(super) fn access(self) -> u16 {
        PUBLIC
            | if matches!(self, Self::FromCode | Self::FromLocale | Self::All(_)) {
                STATIC
            } else {
                0
            }
    }

    pub(super) fn since(self) -> u16 {
        if matches!(self, Self::All(true)) {
            25
        } else if matches!(self, Self::NumericText) {
            9
        } else {
            8
        }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        let locals = match self {
            Self::FromCode => from_code(class, linker, &mut code)?,
            Self::FromLocale => from_locale(class, linker, &mut code)?,
            Self::All(stream) => {
                let locals = available(class, linker, &mut code)?;
                if stream {
                    code.push(W::Call(virtual_call(
                        Builtin::Collections(Class::Set),
                        "stream",
                        "()Ljava/util/stream/Stream;",
                        linker,
                    )?));
                }
                locals
            }
            Self::Read(slot) => {
                field(class, slot, 0, &mut code);
                vec![]
            }
            Self::NumericText => numeric_text(class, linker, &mut code)?,
            Self::Text(display, explicit) => {
                localized(class, display, explicit, linker, &mut code)?;
                vec![]
            }
        };
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}

fn from_code<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const NUMBER: u32 = 1;
    const DIGITS: u32 = 2;
    const RESULT: u32 = 3;
    const NEW_MAP: u32 = 4;
    let chars = linker.classes.load("[C")?;
    let string = linker.runtime_string();
    let release = linker.classes.target_release();
    let map = linker.builtin_instance(HASH_MAP);
    let cache = linker.builtin_global("java/util/Currency/instances", Value::Ref(map));
    let init = constructor(class, HASH_MAP, map, linker)?;
    let get = virtual_call(
        HASH_MAP,
        "get",
        "(Ljava/lang/Object;)Ljava/lang/Object;",
        linker,
    )?;
    let put = virtual_call(
        HASH_MAP,
        "put",
        "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
        linker,
    )?;

    let detail = if release == 17 {
        "Cannot invoke \"Object.hashCode()\" because \"<parameter1>\" is null"
    } else {
        "Cannot invoke \"Object.hashCode()\" because \"key\" is null"
    };
    require(0, detail, linker, code);
    code.extend(standard::text(0, string, chars));
    code.extend([
        W::I32Const(i32::from(release)),
        W::Call(linker.import(Import::CurrencyCodeInfo)),
        W::LocalSet(RESULT),
        W::LocalSet(DIGITS),
        W::LocalTee(NUMBER),
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Empty),
    ]);
    invalid(RESULT, string, chars, linker, code);
    code.extend([
        W::End,
        W::GlobalGet(cache),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::StructNewDefault(map),
        W::LocalTee(NEW_MAP),
        W::Call(init),
        W::LocalGet(NEW_MAP),
        W::GlobalSet(cache),
        W::End,
        W::GlobalGet(cache),
        W::LocalGet(0),
        W::Call(get),
        W::LocalTee(RESULT),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(RESULT),
        W::Return,
        W::End,
        W::LocalGet(0),
        W::LocalGet(NUMBER),
        W::LocalGet(DIGITS),
        W::StructNew(linker.builtin_instance(OWNER)),
        W::LocalSet(RESULT),
        W::GlobalGet(cache),
        W::LocalGet(0),
        W::LocalGet(RESULT),
        W::Call(put),
        W::Drop,
        W::LocalGet(RESULT),
    ]);
    Ok(vec![ValType::I32, ValType::I32, PAYLOAD, PAYLOAD])
}

fn from_locale<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const RESULT: u32 = 1;
    let chars = linker.classes.load("[C")?;
    let string = linker.runtime_string();
    let locale = linker.classes.load_builtin(LOCALE);
    let decode = static_call(class, OWNER, "getInstance", CODE_LOOKUP, linker)?;
    let local = if linker.classes.target_release() == 17 {
        "<parameter1>"
    } else {
        "locale"
    };
    locale_required(0, local, linker, code);
    code.extend([
        W::LocalGet(0),
        cast(locale),
        W::I32Const(0),
        W::ArrayNewDefault(chars),
        W::I32Const(i32::from(linker.classes.target_release())),
        W::Call(linker.import(Import::CurrencyRegion)),
        W::LocalSet(RESULT),
        W::If(BlockType::Empty),
    ]);
    invalid(RESULT, string, chars, linker, code);
    code.extend([
        W::End,
        W::LocalGet(RESULT),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::RefNull(NULL_REF),
        W::Return,
        W::End,
        W::LocalGet(RESULT),
        cast(chars),
        W::StructNew(string),
        W::Call(decode),
    ]);
    Ok(vec![PAYLOAD])
}

fn available<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const CODES: u32 = 0;
    const SET: u32 = 1;
    const CURSOR: u32 = 2;
    const SIZE: u32 = 3;
    let chars = linker.classes.load("[C")?;
    let string = linker.runtime_string();
    let set = linker.builtin_instance(HASH_SET);
    let initialize = constructor(class, HASH_SET, set, linker)?;
    let length = virtual_call(Builtin::String, "length", "()I", linker)?;
    let substring = virtual_call(
        Builtin::String,
        "substring",
        "(II)Ljava/lang/String;",
        linker,
    )?;
    let decode = static_call(class, OWNER, "getInstance", CODE_LOOKUP, linker)?;
    let insert = virtual_call(HASH_SET, "add", "(Ljava/lang/Object;)Z", linker)?;
    code.extend([
        W::I32Const(0),
        W::ArrayNewDefault(chars),
        W::I32Const(i32::from(linker.classes.target_release())),
        W::Call(linker.import(Import::CurrencyCodes)),
        cast(chars),
        W::StructNew(string),
        W::LocalTee(CODES),
        W::Call(length),
        W::LocalSet(SIZE),
        W::StructNewDefault(set),
        W::LocalTee(SET),
        W::Call(initialize),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(CURSOR),
        W::LocalGet(SIZE),
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(SET),
        W::LocalGet(CODES),
        W::LocalGet(CURSOR),
        W::LocalGet(CURSOR),
        W::I32Const(3),
        W::I32Add,
        W::LocalTee(CURSOR),
        W::Call(substring),
        W::Call(decode),
        W::Call(insert),
        W::Drop,
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(SET),
    ]);
    Ok(vec![PAYLOAD, PAYLOAD, ValType::I32, ValType::I32])
}

fn numeric_text<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let string = static_call(class, INTEGER, "toString", "(I)Ljava/lang/String;", linker)?;
    field(class, NUMERIC, 0, code);
    code.extend([
        W::LocalTee(1),
        W::I32Const(100),
        W::I32GeS,
        W::If(BlockType::Empty),
        W::LocalGet(1),
        W::Call(string),
        W::Return,
        W::End,
        W::LocalGet(1),
        W::I32Const(10),
        W::I32LtS,
        W::If(BlockType::Result(PAYLOAD)),
        W::Call(concat::word("00", linker)),
        W::Else,
        W::Call(concat::word("0", linker)),
        W::End,
        W::LocalGet(1),
        W::Call(string),
        W::Call(linker.concatenate_strings(2)),
    ]);
    Ok(vec![ValType::I32])
}

fn localized<R: Read + Seek>(
    class: u32,
    display: bool,
    explicit: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let chars = linker.classes.load("[C")?;
    let string = linker.runtime_string();
    let locale = linker.builtin_instance(LOCALE);
    field(class, CODE, 0, code);
    code.extend(standard::backing(string, chars));
    if explicit {
        if display {
            nonnull(1, linker, code);
        } else {
            let local = if linker.classes.target_release() == 17 {
                "<parameter1>"
            } else {
                "l"
            };
            locale_required(1, local, linker, code);
        }
        code.push(W::LocalGet(1));
    } else {
        let slot = linker.display_locale_slot();
        locale::emit_default(locale, slot, 3, linker, code)?;
    }
    code.extend([
        cast(locale),
        W::I32Const(i32::from(display)),
        W::I32Const(i32::from(linker.classes.target_release())),
        W::Call(linker.import(Import::CurrencyText)),
        cast(chars),
        W::StructNew(string),
    ]);
    Ok(())
}

fn require<R: Read + Seek>(
    local: u32,
    detail: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    if linker.classes.target_release() < 17 {
        nonnull(local, linker, code);
    } else {
        code.extend([W::LocalGet(local), W::RefIsNull, W::If(BlockType::Empty)]);
        let message = concat::word(detail, linker);
        exceptions::throw_new_with_message(
            linker.exception(Builtin::NullPointerException),
            W::Call(message),
            code,
        );
        code.push(W::End);
    }
}

fn locale_required<R: Read + Seek>(
    local: u32,
    parameter: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let detail = format!(
        "Cannot invoke \"java.util.Locale.getUnicodeLocaleType(String)\" because \"{parameter}\" is null"
    );
    require(local, &detail, linker, code);
}

fn invalid<R: Read + Seek>(
    local: u32,
    string: u32,
    chars: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.extend([
        W::LocalGet(local),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        W::RefNull(NULL_REF),
        W::Else,
        W::LocalGet(local),
        cast(chars),
        W::StructNew(string),
        W::End,
        W::LocalSet(local),
    ]);
    exceptions::throw_new_with_message(
        linker.exception(Builtin::IllegalArgumentException),
        W::LocalGet(local),
        code,
    );
}

fn constructor<R: Read + Seek>(
    caller: u32,
    owner: Builtin,
    instance: u32,
    linker: &mut Linker<R>,
) -> Result<u32> {
    Ok(linker
        .construct(
            caller,
            &MethodRef {
                class: owner.name().into(),
                name: "<init>".into(),
                descriptor: "()V".into(),
            },
            instance,
            instance,
        )?
        .expect("collection constructor"))
}
