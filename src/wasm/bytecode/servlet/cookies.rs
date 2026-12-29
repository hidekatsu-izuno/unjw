//! WasmGC cookie objects and the Servlet request/response methods for them.

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, HeapType, Instruction as W, ValType};

use crate::{
    java::classfile::MethodRef,
    wasm::{
        archive_runtime::{self as abi, Import},
        bytecode::{
            Body, collections,
            concat::word,
            exceptions::{self, Builtin, PAYLOAD},
            link::{Linker, NULL_REF},
        },
    },
};

use super::{
    Class, cookie_attributes,
    emit::{cast, get, set},
    parameters::{empty_array, nullable_text},
};

pub(super) const NAME: u32 = 0;
pub(super) const VALUE: u32 = 1;
pub(super) const ATTRIBUTES: u32 = 2;
pub(super) const REQUEST_COOKIES: u32 = 6;

#[derive(Clone, Copy)]
pub(super) enum Attribute {
    Domain,
    MaxAge,
    Path,
    Secure,
    HttpOnly,
}

impl Attribute {
    fn name(self) -> &'static str {
        match self {
            Self::Domain => "Domain",
            Self::MaxAge => "Max-Age",
            Self::Path => "Path",
            Self::Secure => "Secure",
            Self::HttpOnly => "HttpOnly",
        }
    }
}

#[derive(Clone, Copy)]
pub(super) enum Operation {
    Constructor,
    Value,
    Clone,
    Equals,
    Hash,
    GetAttribute(Option<Attribute>),
    SetAttribute(Option<Attribute>),
    Attributes,
    Request,
    Add,
}

impl Operation {
    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        let locals = match self {
            Self::Constructor => {
                let chars = linker.classes.load("[C")?;
                nullable_text(1, linker.runtime_string(), chars, &mut code);
                code.extend([W::Call(linker.import(Import::ServletCookieName)), W::I32Eqz]);
                illegal_if(linker, &mut code);
                for (parameter, field) in [(1, NAME), (2, VALUE)] {
                    code.extend([
                        W::LocalGet(0),
                        cast(class),
                        W::LocalGet(parameter),
                        set(class, field),
                    ]);
                }
                Vec::new()
            }
            Self::Value => {
                code.extend([
                    W::LocalGet(0),
                    cast(class),
                    W::LocalGet(1),
                    set(class, VALUE),
                ]);
                Vec::new()
            }
            Self::Clone => {
                // Attribute changes install a new array, so the copy only shares immutable entries.
                code.extend([W::LocalGet(0), W::Call(linker.object_clone())]);
                Vec::new()
            }
            Self::Equals => {
                let get_class = virtual_call(
                    class,
                    "java/lang/Object",
                    "getClass",
                    "()Ljava/lang/Class;",
                    linker,
                )?;
                code.extend([
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::RefEq,
                    W::If(BlockType::Empty),
                    W::I32Const(1),
                    W::Return,
                    W::End,
                    W::LocalGet(1),
                    W::RefTestNonNull(HeapType::Concrete(class)),
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                    W::I32Const(0),
                    W::Return,
                    W::End,
                    W::LocalGet(0),
                    W::Call(get_class),
                    W::LocalGet(1),
                    W::Call(get_class),
                    W::RefEq,
                    W::If(BlockType::Result(ValType::I32)),
                    W::LocalGet(0),
                    cast(class),
                    W::LocalGet(1),
                    cast(class),
                    W::Call(linker.import(Import::ServletCookieEquals)),
                    W::Else,
                    W::I32Const(0),
                    W::End,
                ]);
                Vec::new()
            }
            Self::Hash => {
                code.extend([
                    W::LocalGet(0),
                    cast(class),
                    W::Call(linker.import(Import::ServletCookieHash)),
                ]);
                Vec::new()
            }
            Self::GetAttribute(attribute) => {
                get_attribute(class, attribute, linker, &mut code)?;
                if matches!(attribute, Some(Attribute::MaxAge)) {
                    vec![PAYLOAD]
                } else {
                    Vec::new()
                }
            }
            Self::SetAttribute(attribute) => {
                set_attribute(class, attribute, linker, &mut code)?;
                Vec::new()
            }
            Self::Attributes => {
                cookie_attributes::attributes(class, linker, &mut code)?;
                Vec::new()
            }
            Self::Request => {
                request(class, linker, &mut code)?;
                vec![PAYLOAD, PAYLOAD, ValType::I32, ValType::I32]
            }
            Self::Add => {
                let cookie = linker.classes.load_builtin(Builtin::Servlet(Class::Cookie));
                code.extend(get(class, 0, 0));
                code.extend([
                    W::LocalGet(1),
                    nullable(cookie),
                    W::Call(linker.import(Import::ServletAddCookie)),
                    W::LocalTee(2),
                    W::I32Const(abi::SERVLET_COOKIE_NULL),
                    W::I32Eq,
                    W::If(BlockType::Empty),
                ]);
                code.extend(exceptions::throw_new(
                    linker.exception(Builtin::NullPointerException),
                ));
                code.extend([
                    W::End,
                    W::LocalGet(2),
                    W::I32Const(abi::SERVLET_COOKIE_INVALID),
                    W::I32Eq,
                ]);
                illegal_if(linker, &mut code);
                vec![ValType::I32]
            }
        };
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}

fn get_attribute<R: Read + Seek>(
    class: u32,
    attribute: Option<Attribute>,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let string = linker.runtime_string();
    if attribute.is_none() {
        code.extend(get(class, ATTRIBUTES, 0));
        code.extend([
            W::RefIsNull,
            W::If(BlockType::Empty),
            W::RefNull(NULL_REF),
            W::Return,
            W::End,
        ]);
        code.push(W::LocalGet(1));
        exceptions::check_nonnull(code, 1, linker.exception(Builtin::NullPointerException));
        code.push(W::Drop);
    }
    if matches!(attribute, Some(Attribute::Secure | Attribute::HttpOnly)) {
        // A missing attribute returns null. Use the non-null empty string
        // as the receiver of equals, matching Cookie's flag semantics.
        code.push(W::Call(word("", linker)));
    }
    code.extend([W::LocalGet(0), cast(class)]);
    code.push(attribute.map_or(W::LocalGet(1), |attribute| {
        W::Call(word(attribute.name(), linker))
    }));
    code.extend([
        cast(string),
        W::Call(linker.import(Import::ServletCookieAttribute)),
    ]);
    match attribute {
        Some(Attribute::MaxAge) => {
            code.extend([
                W::LocalTee(1),
                W::RefIsNull,
                W::If(BlockType::Result(ValType::I32)),
                W::I32Const(-1),
                W::Else,
                W::LocalGet(1),
            ]);
            code.extend([
                W::Call(static_call(
                    class,
                    "java/lang/Integer",
                    "parseInt",
                    "(Ljava/lang/String;)I",
                    linker,
                )?),
                W::End,
            ]);
        }
        Some(Attribute::Secure | Attribute::HttpOnly) => {
            code.push(W::Call(linker.string_equals()));
        }
        _ => {}
    }
    Ok(())
}

fn set_attribute<R: Read + Seek>(
    class: u32,
    attribute: Option<Attribute>,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let string = linker.runtime_string();
    let pairs = linker.classes.load("[Ljava/lang/Object;")?;
    if attribute.is_none() {
        // Servlet 6.1 routes numeric Max-Age values through setMaxAge(int).
        code.extend([
            W::LocalGet(1),
            W::RefIsNull,
            W::I32Eqz,
            W::LocalGet(2),
            W::RefIsNull,
            W::I32Eqz,
            W::I32And,
            W::If(BlockType::Empty),
        ]);
        code.extend([
            W::LocalGet(1),
            W::Call(word("Max-Age", linker)),
            W::Call(virtual_call(
                class,
                "java/lang/String",
                "equalsIgnoreCase",
                "(Ljava/lang/String;)Z",
                linker,
            )?),
            W::If(BlockType::Empty),
        ]);
        code.extend([
            W::LocalGet(0),
            W::LocalGet(2),
            W::Call(static_call(
                class,
                "java/lang/Integer",
                "parseInt",
                "(Ljava/lang/String;)I",
                linker,
            )?),
            W::Call(virtual_call(
                class,
                "jakarta/servlet/http/Cookie",
                "setMaxAge",
                "(I)V",
                linker,
            )?),
            W::Return,
            W::End,
            W::End,
        ]);
    }
    code.extend([W::LocalGet(0), cast(class)]);
    code.push(attribute.map_or(W::LocalGet(1), |attribute| {
        W::Call(word(attribute.name(), linker))
    }));
    code.push(nullable(string));
    match attribute {
        None => code.push(W::LocalGet(2)),
        Some(Attribute::Path) => code.push(W::LocalGet(1)),
        Some(Attribute::Domain) => {
            let locale = Builtin::Collections(collections::Class::Locale);
            let english = linker.object_constant(locale, "ENGLISH");
            let locale = linker.classes.load_builtin(locale);
            code.extend([
                W::LocalGet(1),
                W::RefIsNull,
                W::If(BlockType::Result(PAYLOAD)),
                W::RefNull(NULL_REF),
                W::Else,
                W::Call(linker.initialize(locale)),
                W::LocalGet(1),
                W::GlobalGet(english.index),
                W::Call(virtual_call(
                    class,
                    "java/lang/String",
                    "toLowerCase",
                    "(Ljava/util/Locale;)Ljava/lang/String;",
                    linker,
                )?),
                W::End,
            ]);
        }
        Some(Attribute::MaxAge) => {
            code.extend([
                W::LocalGet(1),
                W::I32Const(0),
                W::I32LtS,
                W::If(BlockType::Result(PAYLOAD)),
                W::RefNull(NULL_REF),
                W::Else,
                W::LocalGet(1),
                W::Call(static_call(
                    class,
                    "java/lang/Integer",
                    "toString",
                    "(I)Ljava/lang/String;",
                    linker,
                )?),
                W::End,
            ]);
        }
        Some(Attribute::Secure | Attribute::HttpOnly) => {
            code.extend([
                W::LocalGet(1),
                W::If(BlockType::Result(PAYLOAD)),
                W::Call(word("", linker)),
                W::Else,
                W::RefNull(NULL_REF),
                W::End,
            ]);
        }
    }
    code.extend([
        nullable(string),
        empty_array(pairs),
        W::Call(linker.import(Import::ServletCookieSetAttribute)),
    ]);
    illegal_if(linker, code);
    Ok(())
}

fn request<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    const PAIRS: u32 = 1;
    const RESULT: u32 = 2;
    const COUNT: u32 = 3;
    const INDEX: u32 = 4;
    let string = linker.runtime_string();
    let pairs = linker.classes.load("[Ljava/lang/String;")?;
    let chars = linker.classes.load("[C")?;
    let cookie = linker.builtin_instance(Builtin::Servlet(Class::Cookie));
    let array = linker.classes.load("[Ljakarta/servlet/http/Cookie;")?;
    code.extend(get(class, REQUEST_COOKIES, 0));
    code.extend([
        W::LocalTee(RESULT),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(RESULT),
        W::Return,
        W::End,
    ]);
    code.extend(get(class, 0, 0));
    code.extend([
        empty_array(pairs),
        W::StructNewDefault(string),
        linker.array_template(chars),
        W::Call(linker.import(Import::ServletRequestCookies)),
        W::LocalTee(PAIRS),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::RefNull(NULL_REF),
        W::Return,
        W::End,
        W::LocalGet(PAIRS),
        cast(pairs),
        W::ArrayLen,
        W::I32Const(1),
        W::I32ShrU,
        W::LocalTee(COUNT),
        W::ArrayNewDefault(array),
        W::LocalSet(RESULT),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(INDEX),
        W::LocalGet(COUNT),
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(RESULT),
        cast(array),
        W::LocalGet(INDEX),
    ]);
    for offset in [0, 1] {
        code.extend([
            W::LocalGet(PAIRS),
            cast(pairs),
            W::LocalGet(INDEX),
            W::I32Const(1),
            W::I32Shl,
            W::I32Const(offset),
            W::I32Add,
            W::ArrayGet(pairs),
        ]);
    }
    code.extend([
        W::RefNull(NULL_REF),
        W::StructNew(cookie),
        W::ArraySet(array),
        W::LocalGet(INDEX),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(INDEX),
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(0),
        cast(class),
        W::LocalGet(RESULT),
        set(class, REQUEST_COOKIES),
        W::LocalGet(RESULT),
    ]);
    Ok(())
}

fn nullable(ty: u32) -> W<'static> {
    W::RefCastNullable(HeapType::Concrete(ty))
}

fn illegal_if<R: Read + Seek>(linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    code.push(W::If(BlockType::Empty));
    code.extend(exceptions::throw_new(
        linker.exception(Builtin::IllegalArgumentException),
    ));
    code.push(W::End);
}

fn static_call<R: Read + Seek>(
    class: u32,
    owner: &str,
    name: &str,
    descriptor: &str,
    linker: &mut Linker<R>,
) -> Result<u32> {
    linker.call(
        class,
        &MethodRef {
            class: owner.into(),
            name: name.into(),
            descriptor: descriptor.into(),
        },
        false,
    )
}

fn virtual_call<R: Read + Seek>(
    class: u32,
    owner: &str,
    name: &str,
    descriptor: &str,
    linker: &mut Linker<R>,
) -> Result<u32> {
    Ok(linker
        .virtual_call(
            class,
            &MethodRef {
                class: owner.into(),
                name: name.into(),
                descriptor: descriptor.into(),
            },
            false,
        )?
        .0)
}
