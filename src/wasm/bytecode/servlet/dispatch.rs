//! Redispatch calls using the existing guest request, response, and filter pipeline.

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, HeapType, Instruction as W, ValType};

use crate::java::classfile::MethodRef;
use crate::wasm::{
    archive_runtime::{self as abi, Import},
    bytecode::{
        Body, concat, enums,
        exceptions::{self, Builtin, PAYLOAD, TAG},
        link::Linker,
        standard,
    },
};

use super::{
    Class,
    deployment::Phase,
    emit::{cast, get, virtual_method},
    parameters::empty_array,
};

#[derive(Clone, Copy)]
pub(super) enum Operation {
    Lookup(i32),
    Call(i32),
    Type,
    Mapping,
    DefaultMapping,
    Values,
    ValueOf,
}

impl Operation {
    pub fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        let builtin = linker
            .classes
            .builtin(class)
            .expect("built-in Servlet method");
        let locals = match self {
            Self::Lookup(mode) => {
                lookup(mode, class, linker, &mut code)?;
                vec![PAYLOAD]
            }
            Self::Call(kind) => {
                dispatch(kind, class, linker, &mut code)?;
                vec![PAYLOAD, PAYLOAD, ValType::I64, ValType::I32, PAYLOAD]
            }
            Self::Type => {
                let builtin = Builtin::Servlet(Class::DispatcherType);
                let dispatcher = linker.classes.load_builtin(builtin);
                code.push(W::Call(linker.initialize(dispatcher)));
                code.extend(get(class, 0, 0));
                code.extend([
                    W::Call(linker.import(Import::ServletDispatchType)),
                    W::LocalSet(1),
                ]);
                for (index, name) in abi::DISPATCH_TYPES.iter().enumerate() {
                    let slot = linker.object_constant(builtin, name).index;
                    code.extend([
                        W::LocalGet(1),
                        W::I32Const(index as i32),
                        W::I32Eq,
                        W::If(BlockType::Empty),
                        W::GlobalGet(slot),
                        W::Return,
                        W::End,
                    ]);
                }
                code.push(W::Unreachable);
                vec![ValType::I32]
            }
            Self::Mapping => {
                mapping("current", class, 1, linker, &mut code)?;
                vec![PAYLOAD]
            }
            Self::DefaultMapping => {
                let empty = concat::word("", linker);
                let implementation = linker.builtin_instance(Builtin::Servlet(Class::MappingImpl));
                code.extend([
                    W::Call(empty),
                    W::Call(empty),
                    W::Call(empty),
                    W::RefNull(super::super::link::NULL_REF),
                    W::StructNew(implementation),
                ]);
                Vec::new()
            }
            Self::Values => {
                enums::values(builtin, linker, &mut code)?;
                Vec::new()
            }
            Self::ValueOf => {
                enums::value_of(builtin, linker, &mut code);
                Vec::new()
            }
        };
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}

fn lookup<R: Read + Seek>(
    mode: i32,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let implementation = linker.builtin_instance(Builtin::Servlet(Class::DispatcherImpl));
    let chars = linker.classes.load("[C")?;
    let string = linker.runtime_string();
    code.extend([W::LocalGet(1), W::RefIsNull, W::If(BlockType::Empty)]);
    code.extend([W::RefNull(super::super::link::NULL_REF), W::Return, W::End]);
    code.extend(standard::text(1, string, chars));
    code.push(W::LocalSet(2));
    if mode == abi::DISPATCH_ABSOLUTE {
        code.extend([
            W::LocalGet(2),
            cast(chars),
            W::ArrayLen,
            W::If(BlockType::Result(ValType::I32)),
            W::LocalGet(2),
            cast(chars),
            W::I32Const(0),
            W::ArrayGetU(chars),
            W::I32Const(i32::from(b'/')),
            W::I32Ne,
            W::Else,
            W::I32Const(1),
            W::End,
            W::If(BlockType::Empty),
        ]);
        throw(Builtin::IllegalArgumentException, linker, code);
        code.push(W::End);
    }
    if mode == abi::DISPATCH_RELATIVE {
        code.extend(get(class, 0, 0));
    } else {
        code.push(W::I64Const(0));
    }
    code.extend([
        W::I32Const(mode),
        W::LocalGet(2),
        cast(chars),
        W::Call(linker.import(Import::ServletDispatcherTarget)),
        W::LocalTee(2),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::RefNull(super::super::link::NULL_REF),
        W::Return,
        W::End,
        W::LocalGet(2),
        W::I32Const(mode),
        W::StructNew(implementation),
    ]);
    Ok(())
}

fn dispatch<R: Read + Seek>(
    kind: i32,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    const REQUEST: u32 = 1;
    const RESPONSE: u32 = 2;
    const TOKEN: u32 = 5;
    const SLOT: u32 = 6;
    const FAILURE: u32 = 7;

    let servlet_exception = Builtin::Servlet(Class::Exception);
    // Standalone archives can link dispatcher methods without deploying a WAR.
    // Only a deployment supplies the callback used for forward and include.
    if linker.servlet_deployment().is_none() {
        throw(servlet_exception, linker, code);
        return Ok(());
    }
    let request = linker
        .classes
        .load_builtin(Builtin::Servlet(Class::RequestImpl));
    let request_wrapper = linker
        .classes
        .load_builtin(Builtin::Servlet(Class::RequestWrapper));
    let response = linker
        .classes
        .load_builtin(Builtin::Servlet(Class::ResponseImpl));
    let response_wrapper = linker
        .classes
        .load_builtin(Builtin::Servlet(Class::ResponseWrapper));
    unwrap_token(
        REQUEST,
        request,
        request_wrapper,
        servlet_exception,
        linker,
        code,
    );
    code.push(W::LocalSet(TOKEN));
    unwrap_token(
        RESPONSE,
        response,
        response_wrapper,
        servlet_exception,
        linker,
        code,
    );
    code.extend([W::LocalGet(TOKEN), W::I64Ne, W::If(BlockType::Empty)]);
    throw(servlet_exception, linker, code);
    code.push(W::End);

    if kind == abi::DISPATCH_FORWARD {
        code.extend([
            W::LocalGet(RESPONSE),
            W::Call(virtual_method(
                class,
                Class::Response,
                "isCommitted",
                "()Z",
                linker,
            )?),
            W::If(BlockType::Empty),
        ]);
        throw(Builtin::IllegalStateException, linker, code);
        code.push(W::End);
    }

    let chars = linker.classes.load("[C")?;
    code.push(W::LocalGet(TOKEN));
    code.extend(get(class, 0, 0));
    code.push(cast(chars));
    code.extend(get(class, 1, 0));
    code.extend([
        W::I32Const(kind),
        W::Call(linker.import(Import::ServletDispatchBegin)),
        W::LocalTee(SLOT),
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Empty),
        W::LocalGet(SLOT),
        W::I32Const(abi::DISPATCH_NOT_FOUND),
        W::I32Eq,
        W::If(BlockType::Empty),
    ]);
    if kind == abi::DISPATCH_FORWARD {
        code.push(W::Return);
    } else {
        throw(Builtin::FileNotFoundException, linker, code);
    }
    code.extend([
        W::End,
        W::LocalGet(SLOT),
        W::I32Const(abi::DISPATCH_COMMITTED),
        W::I32Eq,
        W::If(BlockType::Empty),
    ]);
    throw(Builtin::IllegalStateException, linker, code);
    code.push(W::End);
    throw(servlet_exception, linker, code);
    code.push(W::End);

    code.push(W::Block(BlockType::Empty));
    exceptions::open_catch(code);
    code.extend([
        W::LocalGet(SLOT),
        W::LocalGet(TOKEN),
        W::LocalGet(REQUEST),
        W::LocalGet(RESPONSE),
        W::Call(linker.servlet_phase(Phase::Dispatch)),
        W::Br(2),
    ]);
    exceptions::close_catch(code);
    code.extend([
        W::LocalSet(FAILURE),
        W::End,
        W::LocalGet(TOKEN),
        W::LocalGet(FAILURE),
        W::RefIsNull,
        W::Call(linker.import(Import::ServletDispatchEnd)),
        W::LocalGet(FAILURE),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::Return,
        W::End,
    ]);
    for exception in [
        Builtin::RuntimeException,
        Builtin::IOException,
        servlet_exception,
    ] {
        code.extend([
            W::LocalGet(FAILURE),
            W::RefTestNonNull(HeapType::Concrete(linker.exception(exception))),
            W::If(BlockType::Empty),
            W::LocalGet(FAILURE),
            W::Throw(TAG),
            W::End,
        ]);
    }
    let class = linker.exception(servlet_exception);
    exceptions::wrap_cause(class, FAILURE, linker, code)?;
    code.push(W::Throw(TAG));
    Ok(())
}

pub(super) fn unwrap_token<R: Read + Seek>(
    input: u32,
    base: u32,
    wrapper: u32,
    invalid: Builtin,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    const CURRENT: u32 = 3;
    const AHEAD: u32 = 4;
    code.extend([
        W::LocalGet(input),
        W::LocalTee(CURRENT),
        W::LocalSet(AHEAD),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(CURRENT),
        W::RefTestNonNull(HeapType::Concrete(base)),
        W::BrIf(1),
        W::LocalGet(CURRENT),
        W::RefTestNonNull(HeapType::Concrete(wrapper)),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    throw(invalid, linker, code);
    code.push(W::End);
    code.extend(get(wrapper, 0, CURRENT));
    code.push(W::LocalSet(CURRENT));
    // Advance the second pointer twice to detect a cycle in user wrappers.
    for _ in 0..2 {
        code.extend([
            W::LocalGet(AHEAD),
            W::RefTestNonNull(HeapType::Concrete(wrapper)),
            W::If(BlockType::Empty),
        ]);
        code.extend(get(wrapper, 0, AHEAD));
        code.extend([W::LocalSet(AHEAD), W::End]);
    }
    code.extend([
        W::LocalGet(AHEAD),
        W::RefTestNonNull(HeapType::Concrete(wrapper)),
        W::LocalGet(CURRENT),
        W::LocalGet(AHEAD),
        W::RefEq,
        W::I32And,
        W::If(BlockType::Empty),
    ]);
    throw(invalid, linker, code);
    code.extend([W::End, W::Br(0), W::End, W::End]);
    code.extend(get(base, 0, CURRENT));
}

pub(super) fn get_attribute<R: Read + Seek>(
    class: u32,
    result: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let remap = linker.classes.servlet_namespace_remapped();
    for scope in ["forward", "include", "async"] {
        let equals = linker.string_equals();
        let attribute = concat::word(&format!("jakarta.servlet.{scope}.mapping"), linker);
        code.extend([W::LocalGet(1), W::Call(attribute), W::Call(equals)]);
        if remap {
            let attribute = concat::word(&format!("javax.servlet.{scope}.mapping"), linker);
            code.extend([
                W::LocalGet(1),
                W::Call(attribute),
                W::Call(equals),
                W::I32Or,
            ]);
        }
        code.push(W::If(BlockType::Empty));
        mapping(scope, class, result, linker, code)?;
        return_attribute(result, code);
        code.push(W::End);
    }
    let chars = linker.classes.load("[C")?;
    let string = linker.runtime_string();
    code.extend(get(class, 0, 0));
    code.push(W::I32Const(if remap {
        abi::SERVLET_LEGACY_DISPATCH_ATTRIBUTE
    } else {
        abi::SERVLET_DISPATCH_ATTRIBUTE
    }));
    code.extend(standard::text(1, string, chars));
    code.extend([
        W::I32Const(0),
        W::ArrayNewDefault(chars),
        W::Call(linker.import(Import::ServletText)),
        W::LocalTee(result),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(result),
        W::StructNew(string),
        W::Return,
        W::End,
    ]);
    Ok(())
}

pub(super) fn attribute_names<R: Read + Seek>(
    request: u32,
    array: u32,
    names: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let chars = linker.classes.load("[C")?;
    let string = linker.runtime_string();
    let import = if linker.classes.servlet_namespace_remapped() {
        Import::ServletLegacyDispatchAttributeNames
    } else {
        Import::ServletDispatchAttributeNames
    };
    code.extend(get(request, 0, 0));
    code.extend([
        W::LocalGet(names),
        cast(array),
        W::StructNewDefault(string),
        empty_array(chars),
        W::Call(linker.import(import)),
        cast(array),
    ]);
    Ok(())
}

fn return_attribute(local: u32, code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalTee(local),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(local),
        W::Return,
        W::End,
    ]);
}

fn mapping<R: Read + Seek>(
    scope: &str,
    request: u32,
    scratch: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let implementation = linker.builtin_instance(Builtin::Servlet(Class::MappingImpl));
    let string = linker.runtime_string();
    let chars = linker.classes.load("[C")?;
    let null = W::RefNull(super::super::link::NULL_REF);
    let cache = linker.import(Import::ServletMapping);
    let index = abi::SERVLET_MAPPING_SCOPES
        .iter()
        .position(|&s| s == scope)
        .unwrap() as i32;
    code.extend(get(request, 0, 0));
    code.extend([
        W::I32Const(index),
        null.clone(),
        W::Call(cache),
        W::LocalTee(scratch),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
    ]);
    let scope = concat::word(scope, linker);
    let servlet_text = linker.import(Import::ServletText);
    let text = |field, code: &mut Vec<W<'static>>| {
        code.extend(get(request, 0, 0));
        code.extend([W::I32Const(field), W::Call(scope)]);
        code.extend(standard::backing(string, chars));
        code.extend([
            W::I32Const(0),
            W::ArrayNewDefault(chars),
            W::Call(servlet_text),
        ]);
    };
    text(abi::SERVLET_MAPPING_PATTERN, code);
    code.extend([
        W::LocalTee(scratch),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        null.clone(),
        W::Else,
    ]);
    code.extend(get(request, 0, 0));
    code.extend([
        W::I32Const(index),
        W::LocalGet(scratch),
        W::StructNew(string),
    ]);
    text(abi::SERVLET_MAPPING_VALUE, code);
    code.extend([
        W::LocalTee(scratch),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        null,
        W::Else,
        W::LocalGet(scratch),
        W::StructNew(string),
        W::End,
    ]);
    text(abi::SERVLET_MAPPING_NAME, code);
    code.push(W::StructNew(string));
    text(abi::SERVLET_MAPPING_KIND, code);
    let value_of = MethodRef {
        class: Class::MappingMatch.name().into(),
        name: "valueOf".into(),
        descriptor: "(Ljava/lang/String;)Ljakarta/servlet/http/MappingMatch;".into(),
    };
    code.extend([
        W::StructNew(string),
        W::Call(linker.call(request, &value_of, false)?),
        W::StructNew(implementation),
        W::Call(cache),
        W::End,
        W::Else,
        W::LocalGet(scratch),
        W::End,
    ]);
    Ok(())
}

fn throw<R: Read + Seek>(exception: Builtin, linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    code.extend(exceptions::throw_new(linker.exception(exception)));
}
