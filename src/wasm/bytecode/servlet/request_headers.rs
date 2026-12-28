//! Enumerated and typed HttpServletRequest header access.

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, Instruction as W, ValType};

use crate::{
    java::classfile::MethodRef,
    wasm::{
        archive_runtime::{Import, SERVLET_INVALID_HEADER_DATE},
        bytecode::{
            Body,
            arrays::ARRAY_HEAP,
            collections,
            exceptions::{self, Builtin, PAYLOAD},
            link::Linker,
            standard,
        },
    },
};

use super::{
    Class, QUERY_STRING,
    emit::{cast, get, set, virtual_method},
    parameters::{empty_array, nullable_text},
};

#[derive(Clone, Copy)]
pub(super) enum Method {
    Names,
    Values,
    Integer,
    Date,
    Locale(bool),
}

impl Method {
    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        let locals = match self {
            Self::Names | Self::Values => {
                let names = matches!(self, Self::Names);
                let chars = linker.classes.load("[C")?;
                let string = linker.runtime_string();
                let array = linker.classes.load("[Ljava/lang/Object;")?;
                code.extend(get(class, 0, 0));
                code.push(W::I32Const(i32::from(names)));
                if names {
                    code.push(W::RefNull(ARRAY_HEAP));
                } else {
                    nullable_text(1, string, chars, &mut code);
                }
                code.extend([
                    empty_array(array),
                    W::StructNewDefault(string),
                    linker.array_template(chars),
                    W::Call(linker.import(Import::ServletRequestHeaders)),
                ]);
                collections::enumerate(1, linker, &mut code);
                vec![]
            }
            Self::Integer | Self::Date => {
                const VALUE: u32 = 2;
                const DATE: u32 = 3;
                let wide = matches!(self, Self::Date);
                let kind = if wide { ValType::I64 } else { ValType::I32 };
                let header =
                    virtual_method(class, Class::HttpRequest, "getHeader", QUERY_STRING, linker)?;
                code.extend([
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::Call(header),
                    W::LocalTee(VALUE),
                    W::RefIsNull,
                    W::If(BlockType::Result(kind)),
                    if wide {
                        W::I64Const(-1)
                    } else {
                        W::I32Const(-1)
                    },
                    W::Else,
                ]);
                let mut locals = vec![PAYLOAD];
                if wide {
                    let chars = linker.classes.load("[C")?;
                    let string = linker.runtime_string();
                    code.extend(standard::text(VALUE, string, chars));
                    code.extend([
                        W::Call(linker.import(Import::ServletParseHeaderDate)),
                        W::LocalTee(DATE),
                        W::I64Const(SERVLET_INVALID_HEADER_DATE),
                        W::I64Eq,
                        W::If(BlockType::Empty),
                    ]);
                    exceptions::throw_new_with_message(
                        linker.exception(Builtin::IllegalArgumentException),
                        W::LocalGet(VALUE),
                        &mut code,
                    );
                    code.extend([W::End, W::LocalGet(DATE)]);
                    locals.push(ValType::I64);
                } else {
                    let parse = linker.call(
                        class,
                        &MethodRef {
                            class: "java/lang/Integer".into(),
                            name: "parseInt".into(),
                            descriptor: "(Ljava/lang/String;)I".into(),
                        },
                        false,
                    )?;
                    code.extend([W::LocalGet(VALUE), W::Call(parse)]);
                }
                code.push(W::End);
                locals
            }
            Self::Locale(all) => {
                locales(class, all, linker, &mut code)?;
                vec![PAYLOAD; 2]
            }
        };
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}

fn locales<R: Read + Seek>(
    class: u32,
    all: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    const LOCALES: u32 = 7;
    const VALUES: u32 = 1;
    let overflow = linker.exception(Builtin::IllegalArgumentException);
    const ERROR: u32 = 2;
    let array = linker.classes.load("[Ljava/lang/Object;")?;
    let locale = linker.builtin_instance(Builtin::Collections(collections::Class::Locale));
    let string = linker.runtime_string();
    let chars = linker.classes.load("[C")?;
    let default_locale = linker.call(
        class,
        &MethodRef {
            class: "java/util/Locale".into(),
            name: "getDefault".into(),
            descriptor: "()Ljava/util/Locale;".into(),
        },
        false,
    )?;
    code.extend(get(class, LOCALES, 0));
    code.extend([W::LocalTee(VALUES), W::RefIsNull, W::If(BlockType::Empty)]);
    code.extend(get(class, 0, 0));
    code.extend([
        W::I32Const(i32::from(linker.classes.target_release())),
        W::StructNewDefault(locale),
        W::StructNewDefault(string),
        linker.array_template(chars),
        empty_array(array),
        W::Call(linker.import(Import::ServletRequestLocalePreferences)),
        W::LocalSet(ERROR),
        W::LocalTee(VALUES),
        cast(array),
        W::ArrayLen,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::Call(default_locale),
        W::ArrayNewFixed {
            array_type_index: array,
            array_size: 1,
        },
        W::LocalSet(VALUES),
        W::End,
        W::LocalGet(0),
        cast(class),
        W::LocalGet(VALUES),
        // Cache the prefix (or the fallback for a zero limit) before throwing.
        set(class, LOCALES),
        W::LocalGet(ERROR),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    exceptions::throw_new_with_detail(
        overflow,
        [W::LocalGet(ERROR), cast(chars), W::StructNew(string)],
        code,
    );
    code.extend([W::End, W::End, W::LocalGet(VALUES)]);
    if all {
        collections::enumerate(1, linker, code);
    } else {
        code.extend([cast(array), W::I32Const(0), W::ArrayGet(array)]);
    }
    Ok(())
}
