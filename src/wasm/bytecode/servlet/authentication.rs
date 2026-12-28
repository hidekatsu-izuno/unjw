//! Expose the host's request-scoped BASIC identity as Servlet request methods.

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, Instruction as W, ValType};

use crate::wasm::{
    archive_runtime::{Import, servlet_authentication as abi},
    bytecode::{
        arrays::ARRAY_HEAP,
        exceptions::{Builtin, PAYLOAD},
        link::{Linker, NULL_REF},
        standard,
    },
};

use super::{Class, emit::get};

#[derive(Clone, Copy)]
pub(super) enum Method {
    Principal,
    Role,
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
        match self {
            Self::Role => {
                code.extend([
                    W::LocalGet(1),
                    W::RefIsNull,
                    W::If(BlockType::Result(ValType::I32)),
                    W::I32Const(0),
                    W::Else,
                ]);
                code.extend(get(class, 0, 0));
                code.push(W::I32Const(abi::IS_USER_IN_ROLE));
                code.extend(standard::text(1, string, chars));
                code.extend([
                    W::Call(linker.import(Import::ServletAuthentication)),
                    W::End,
                ]);
                Ok(Vec::new())
            }
            Self::Principal => {
                const CACHED: u32 = 1;
                let cache = linker.import(Import::ServletRequestIdentity);
                let principal = linker.builtin_instance(Builtin::Servlet(Class::PrincipalImpl));
                code.extend(get(class, 0, 0));
                code.extend([
                    W::I32Const(abi::PRINCIPAL_SLOT),
                    W::RefNull(NULL_REF),
                    W::Call(cache),
                    W::LocalTee(CACHED),
                    W::RefIsNull,
                    W::If(BlockType::Result(PAYLOAD)),
                ]);
                code.extend(get(class, 0, 0));
                code.extend([
                    W::I32Const(abi::REMOTE_USER),
                    W::RefNull(ARRAY_HEAP),
                    linker.array_template(chars),
                    W::Call(linker.import(Import::ServletText)),
                    W::LocalTee(CACHED),
                    W::RefIsNull,
                    W::If(BlockType::Result(PAYLOAD)),
                    W::RefNull(NULL_REF),
                    W::Else,
                ]);
                code.extend(get(class, 0, 0));
                code.extend([
                    W::I32Const(abi::PRINCIPAL_SLOT),
                    W::LocalGet(CACHED),
                    W::StructNew(string),
                    W::StructNew(principal),
                    W::Call(cache),
                    W::End,
                    W::Else,
                    W::LocalGet(CACHED),
                    W::End,
                ]);
                Ok(vec![PAYLOAD])
            }
        }
    }
}

pub(super) fn flag(token: W<'static>, operation: i32, import: u32) -> [W<'static>; 5] {
    [
        token,
        W::I32Const(operation),
        W::RefNull(ARRAY_HEAP),
        W::Call(import),
        W::Drop,
    ]
}
