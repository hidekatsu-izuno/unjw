//! Request parameter views exposed as Java Strings, arrays, and collections.

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, HeapType, Instruction as W, ValType};

use crate::{
    java::classfile::MethodRef,
    wasm::{
        archive_runtime::{Import, servlet_parameters as abi},
        bytecode::{
            Body,
            arrays::ARRAY_HEAP,
            collections, concat, documents,
            exceptions::{self, Builtin, PAYLOAD, TAG},
            link::{Linker, NULL_REF},
            standard,
        },
    },
};

use super::{
    Class,
    emit::{cast, get},
};

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Method {
    Get(i32),
    SetEncoding(bool),
    DefaultCharset,
    SetContextEncoding(bool),
    ContextCharset(bool),
    ResponseText(i32, bool),
    DefaultResponseCharset,
}

const CHARSET: Builtin = Builtin::Document(documents::Class::Charset);
pub(super) const ENCODING_ERROR: Builtin = Builtin::Document(documents::Class::UnsupportedEncoding);

impl Method {
    pub(super) fn emit<R: Read + Seek>(
        self,
        request: u32,
        linker: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        let locals = match self {
            Self::Get(mode) => {
                let dispatch = matches!(mode, abi::FIRST | abi::VALUES);
                let named = dispatch || abi::is_rest_values(mode);
                let status = 1 + u32::from(named);
                let result = status + 1;
                let string = linker.runtime_string();
                let chars = linker.classes.load("[C")?;
                let pairs = linker.classes.load("[Ljava/lang/Object;")?;
                let values = linker.classes.load("[Ljava/lang/String;")?;
                if mode == abi::MAP {
                    code.extend(get(request, 0, 0));
                    code.extend([
                        W::RefNull(NULL_REF),
                        W::Call(linker.import(Import::ServletParameterMap)),
                        W::LocalTee(result),
                        W::RefIsNull,
                        W::I32Eqz,
                        W::If(BlockType::Empty),
                        W::LocalGet(result),
                        W::Return,
                        W::End,
                    ]);
                }
                code.extend(get(request, 0, 0));
                if mode == abi::FIRST {
                    // Return just the backing array. Construct the String here
                    // instead of allocating map/array templates on every read.
                    nullable_text(1, string, chars, &mut code);
                    code.extend([
                        linker.array_template(chars),
                        W::Call(linker.import(Import::ServletParameterFirst)),
                        W::LocalSet(result),
                        W::LocalSet(status),
                    ]);
                } else {
                    code.push(W::I32Const(if dispatch { mode | abi::DISPATCH_AWARE } else { mode }));
                    if named {
                        nullable_text(1, string, chars, &mut code);
                    } else {
                        code.push(W::RefNull(ARRAY_HEAP));
                    }
                    code.extend([
                        empty_array(pairs),
                        empty_array(values),
                        W::StructNewDefault(string),
                        linker.array_template(chars),
                        W::Call(linker.import(Import::ServletParameters)),
                        W::LocalSet(result),
                        W::LocalSet(status),
                    ]);
                }
                if dispatch {
                    // Tomcat's dispatch wrapper reads the same arrays exposed
                    // by getParameterMap. The original request returns copies.
                    let map = virtual_call(
                        request,
                        Builtin::Servlet(Class::RequestImpl),
                        "getParameterMap",
                        "()Ljava/util/Map;",
                        linker,
                    )?;
                    let lookup = virtual_call(
                        request,
                        Builtin::Collections(collections::Class::Map),
                        "get",
                        "(Ljava/lang/Object;)Ljava/lang/Object;",
                        linker,
                    )?;
                    code.extend([
                        W::LocalGet(status),
                        W::I32Const(abi::USE_MAP),
                        W::I32Eq,
                        W::If(BlockType::Empty),
                        W::LocalGet(0),
                        W::Call(map),
                        W::LocalGet(1),
                        W::Call(lookup),
                    ]);
                    if mode == abi::FIRST {
                        code.extend([
                            W::LocalTee(result),
                            W::RefIsNull,
                            W::If(BlockType::Empty),
                            W::RefNull(NULL_REF),
                            W::Return,
                            W::End,
                            W::LocalGet(result),
                            cast(values),
                            W::I32Const(0),
                            W::ArrayGet(values),
                        ]);
                    }
                    code.extend([W::Return, W::End]);
                }
                for (failure, message) in [
                    (abi::INVALID, "Invalid Servlet request parameter"),
                    (abi::LIMIT, "Servlet request parameter limit exceeded"),
                    (abi::IO, "Unable to read the Servlet form body"),
                    (
                        abi::REENTRANT,
                        "Servlet request parameters are being parsed",
                    ),
                ] {
                    code.extend([
                        W::LocalGet(status),
                        W::I32Const(failure),
                        W::I32Eq,
                        W::If(BlockType::Empty),
                    ]);
                    let text = concat::word(message, linker);
                    exceptions::throw_new_with_message(
                        linker.exception(Builtin::IllegalStateException),
                        W::Call(text),
                        &mut code,
                    );
                    code.push(W::End);
                }
                let mut locals = vec![ValType::I32, PAYLOAD];
                if mode == abi::MAP {
                    map_from_pairs(pairs, result, request, linker, &mut code)?;
                    code.push(W::Call(linker.call(
                        request,
                        &MethodRef {
                            class: collections::Class::Collections.name().into(),
                            name: "unmodifiableMap".into(),
                            descriptor: "(Ljava/util/Map;)Ljava/util/Map;".into(),
                        },
                        false,
                    )?));
                    code.push(W::LocalSet(result));
                    code.extend(get(request, 0, 0));
                    code.extend([
                        W::LocalGet(result),
                        W::Call(linker.import(Import::ServletParameterMap)),
                    ]);
                    locals.extend([PAYLOAD, ValType::I32]);
                } else if mode == abi::FIRST {
                    code.extend([
                        W::LocalGet(result),
                        W::RefIsNull,
                        W::If(BlockType::Result(PAYLOAD)),
                        W::RefNull(NULL_REF),
                        W::Else,
                        W::LocalGet(result),
                        W::StructNew(string),
                        W::End,
                    ]);
                } else {
                    code.push(W::LocalGet(result));
                    if mode == abi::NAMES {
                        collections::enumerate(1, linker, &mut code);
                    }
                }
                locals
            }
            Self::SetEncoding(charset) => {
                if charset {
                    charset_name(request, linker, &mut code)?;
                }
                code.extend(get(request, 0, 0));
                nullable_text(
                    1,
                    linker.runtime_string(),
                    linker.classes.load("[C")?,
                    &mut code,
                );
                code.push(W::Call(linker.import(Import::ServletSetRequestEncoding)));
                if charset {
                    code.push(W::Drop);
                } else {
                    code.push(W::If(BlockType::Empty));
                    exceptions::throw_new_with_message(
                        linker.exception(ENCODING_ERROR),
                        W::LocalGet(1),
                        &mut code,
                    );
                    code.push(W::End);
                }
                Vec::new()
            }
            Self::DefaultCharset => {
                let name = virtual_call(request, CHARSET, "name", "()Ljava/lang/String;", linker)?;
                let setter = virtual_call(
                    request,
                    Builtin::Servlet(Class::Request),
                    "setCharacterEncoding",
                    "(Ljava/lang/String;)V",
                    linker,
                )?;
                exceptions::open_catch(&mut code);
                code.extend([
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::Call(name),
                    W::Call(setter),
                    W::Return,
                ]);
                exceptions::close_catch(&mut code);
                code.extend([
                    W::LocalTee(2),
                    W::RefTestNonNull(HeapType::Concrete(linker.exception(ENCODING_ERROR))),
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                    W::LocalGet(2),
                    W::Throw(TAG),
                    W::End,
                ]);
                vec![PAYLOAD]
            }
            Self::SetContextEncoding(response) => {
                nullable_text(
                    1,
                    linker.runtime_string(),
                    linker.classes.load("[C")?,
                    &mut code,
                );
                code.extend([
                    W::Call(linker.import(if response {
                        Import::ServletSetContextResponseEncoding
                    } else {
                        Import::ServletSetContextRequestEncoding
                    })),
                    W::If(BlockType::Empty),
                ]);
                code.extend(exceptions::throw_new(
                    linker.exception(Builtin::IllegalStateException),
                ));
                code.push(W::End);
                Vec::new()
            }
            Self::ContextCharset(_) | Self::DefaultResponseCharset => {
                let (owner, setter) = match self {
                    Self::ContextCharset(true) => (Class::Context, "setResponseCharacterEncoding"),
                    Self::ContextCharset(false) => (Class::Context, "setRequestCharacterEncoding"),
                    _ => (Class::Response, "setCharacterEncoding"),
                };
                let name = virtual_call(request, CHARSET, "name", "()Ljava/lang/String;", linker)?;
                let setter = virtual_call(
                    request,
                    Builtin::Servlet(owner),
                    setter,
                    "(Ljava/lang/String;)V",
                    linker,
                )?;
                code.extend([
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::Call(name),
                    W::Call(setter),
                ]);
                Vec::new()
            }
            Self::ResponseText(field, charset) => {
                if charset {
                    charset_name(request, linker, &mut code)?;
                }
                code.extend(get(request, 0, 0));
                code.push(W::I32Const(field));
                nullable_text(
                    1,
                    linker.runtime_string(),
                    linker.classes.load("[C")?,
                    &mut code,
                );
                code.extend([
                    W::Call(linker.import(Import::ServletSetResponseText)),
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                ]);
                code.extend(exceptions::throw_new(
                    linker.exception(Builtin::IllegalStateException),
                ));
                code.push(W::End);
                Vec::new()
            }
        };
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}

fn charset_name<R: Read + Seek>(
    caller: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let name = virtual_call(caller, CHARSET, "name", "()Ljava/lang/String;", linker)?;
    code.extend([
        W::LocalGet(1),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        W::RefNull(NULL_REF),
        W::Else,
        W::LocalGet(1),
        W::Call(name),
        W::End,
        W::LocalSet(1),
    ]);
    Ok(())
}

pub(super) fn nullable_text(local: u32, string: u32, chars: u32, code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalGet(local),
        W::RefIsNull,
        W::If(BlockType::Result(ValType::Ref(wasm_encoder::RefType {
            nullable: true,
            heap_type: ARRAY_HEAP,
        }))),
        W::RefNull(ARRAY_HEAP),
        W::Else,
    ]);
    code.extend(standard::text(local, string, chars));
    code.push(W::End);
}

pub(super) fn empty_array(array: u32) -> W<'static> {
    W::ArrayNewFixed {
        array_type_index: array,
        array_size: 0,
    }
}

pub(super) fn map_from_pairs<R: Read + Seek>(
    pairs: u32,
    result: u32,
    caller: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let map = result + 1;
    let index = map + 1;
    let linked = Builtin::Collections(collections::Class::LinkedHashMap);
    let implementation = linker.builtin_instance(linked);
    let constructor = linker
        .construct(
            caller,
            &MethodRef {
                class: linked.name().into(),
                name: "<init>".into(),
                descriptor: "()V".into(),
            },
            implementation,
            implementation,
        )?
        .expect("LinkedHashMap constructor");
    let put = virtual_call(
        caller,
        linked,
        "put",
        "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
        linker,
    )?;
    code.extend([
        W::StructNewDefault(implementation),
        W::LocalTee(map),
        W::Call(constructor),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(index),
        W::LocalGet(result),
        cast(pairs),
        W::ArrayLen,
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(map),
        W::LocalGet(result),
        cast(pairs),
        W::LocalGet(index),
        W::ArrayGet(pairs),
        W::LocalGet(result),
        cast(pairs),
        W::LocalGet(index),
        W::I32Const(1),
        W::I32Add,
        W::ArrayGet(pairs),
        W::Call(put),
        W::Drop,
        W::LocalGet(index),
        W::I32Const(2),
        W::I32Add,
        W::LocalSet(index),
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(map),
    ]);
    Ok(())
}

fn virtual_call<R: Read + Seek>(
    from: u32,
    class: Builtin,
    name: &str,
    descriptor: &str,
    linker: &mut Linker<R>,
) -> Result<u32> {
    let target = MethodRef {
        class: class.name().into(),
        name: name.into(),
        descriptor: descriptor.into(),
    };
    Ok(linker.virtual_call(from, &target, class.is_interface())?.0)
}
