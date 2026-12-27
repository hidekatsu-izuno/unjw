//! Java response dispatch for programmatic Servlet authentication.

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, Instruction as W, ValType};

use crate::wasm::{
    archive_runtime::{Import, servlet_credentials as abi},
    bytecode::{
        arrays::ARRAY_HEAP,
        exceptions::{self, Builtin},
        link::Linker,
        standard,
    },
};

use super::{
    Class, GET_STRING, SET_HEADER,
    emit::{array_ref, get, virtual_method},
    parameters::empty_array,
};

#[derive(Clone, Copy)]
pub(super) enum Method {
    Authenticate,
    Login,
    Logout,
}

impl Method {
    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        let chars = linker.classes.load("[C")?;
        let string = linker.runtime_string();
        let credentials = linker.import(Import::ServletCredentials);
        let (operation, result) = match self {
            Self::Authenticate => {
                let committed =
                    virtual_method(class, Class::Response, "isCommitted", "()Z", linker)?;
                code.extend([W::LocalGet(1), W::Call(committed), W::If(BlockType::Empty)]);
                fail(
                    Builtin::IllegalStateException,
                    "Cannot call authenticate() after the response has been committed",
                    linker,
                    code,
                );
                code.push(W::End);
                (abi::AUTHENTICATE, 2)
            }
            Self::Login => (abi::LOGIN, 3),
            Self::Logout => (abi::LOGOUT, 0),
        };
        code.extend(get(class, 0, 0));
        code.push(W::I32Const(operation));
        if matches!(self, Self::Login) {
            for local in [1, 2] {
                code.extend([
                    W::LocalGet(local),
                    W::RefIsNull,
                    W::If(BlockType::Result(array_ref())),
                    W::RefNull(ARRAY_HEAP),
                    W::Else,
                ]);
                code.extend(standard::text(local, string, chars));
                code.push(W::End);
            }
        } else {
            code.extend([W::RefNull(ARRAY_HEAP), W::RefNull(ARRAY_HEAP)]);
        }
        code.push(W::Call(credentials));
        if matches!(self, Self::Logout) {
            code.push(W::Drop);
            return Ok(Vec::new());
        }
        code.extend([W::LocalTee(result), W::I32Const(abi::ROTATE), W::I32Eq]);
        code.push(W::If(BlockType::Empty));
        rotate(class, 0, credentials, linker, code)?;
        code.extend([W::I32Const(abi::SUCCESS), W::LocalSet(result), W::End]);
        match self {
            Self::Authenticate => {
                code.extend([
                    W::LocalGet(result),
                    W::I32Const(abi::FAILED),
                    W::I32Eq,
                    W::If(BlockType::Empty),
                    W::LocalGet(1),
                    W::I32Const(403),
                    W::Call(virtual_method(class, Class::HttpResponse, "sendError", "(I)V", linker)?),
                    W::End,
                    W::LocalGet(result),
                    W::I32Const(abi::CHALLENGE),
                    W::I32Eq,
                    W::If(BlockType::Empty),
                    W::LocalGet(1),
                ]);
                let header = linker
                    .string_literal(&"WWW-Authenticate".encode_utf16().collect::<Vec<_>>())
                    .1;
                code.push(W::Call(header));
                code.extend(get(class, 0, 0));
                code.extend([
                    W::I32Const(abi::CHALLENGE_TEXT),
                    W::RefNull(ARRAY_HEAP),
                    empty_array(chars),
                    W::Call(linker.import(Import::ServletText)),
                    W::StructNew(string),
                    W::Call(virtual_method(
                        class,
                        Class::HttpResponse,
                        "setHeader",
                        SET_HEADER,
                        linker,
                    )?),
                    W::LocalGet(1),
                    W::I32Const(401),
                    W::Call(virtual_method(
                        class,
                        Class::HttpResponse,
                        "sendError",
                        "(I)V",
                        linker,
                    )?),
                    W::End,
                    W::LocalGet(result),
                    W::I32Const(abi::SUCCESS),
                    W::I32Eq,
                ]);
            }
            Self::Login => {
                let error = Builtin::Servlet(Class::Exception);
                code.extend([
                    W::LocalGet(result),
                    W::I32Const(abi::ALREADY_AUTHENTICATED),
                    W::I32Eq,
                    W::If(BlockType::Empty),
                ]);
                fail(
                    error,
                    "This request has already been authenticated",
                    linker,
                    code,
                );
                code.extend([
                    W::End,
                    W::LocalGet(result),
                    W::I32Const(abi::SUCCESS),
                    W::I32Ne,
                    W::If(BlockType::Empty),
                ]);
                fail(error, "Login failed", linker, code);
                code.push(W::End);
            }
            Self::Logout => unreachable!(),
        }
        Ok(vec![ValType::I32])
    }
}

pub(super) fn rotate<R: Read + Seek>(
    class: u32,
    request: u32,
    credentials: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    rotation(class, request, rotator(class, linker)?, credentials, code);
    Ok(())
}

pub(super) fn rotator<R: Read + Seek>(class: u32, linker: &mut Linker<R>) -> Result<u32> {
    virtual_method(
        class,
        Class::HttpRequest,
        "changeSessionId",
        GET_STRING,
        linker,
    )
}

pub(super) fn rotation(
    class: u32,
    request: u32,
    rotator: u32,
    credentials: u32,
    code: &mut Vec<W<'static>>,
) {
    code.extend([W::LocalGet(request), W::Call(rotator), W::Drop]);
    code.extend(get(class, 0, request));
    code.extend([
        W::I32Const(abi::CACHE),
        W::RefNull(ARRAY_HEAP),
        W::RefNull(ARRAY_HEAP),
        W::Call(credentials),
        W::Drop,
    ]);
}

fn fail<R: Read + Seek>(
    kind: Builtin,
    message: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let message = linker
        .string_literal(&message.encode_utf16().collect::<Vec<_>>())
        .1;
    exceptions::throw_new_with_message(linker.exception(kind), W::Call(message), code);
}
