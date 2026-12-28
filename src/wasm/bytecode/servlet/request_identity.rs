//! Stable request identifiers and connection-scoped ServletConnection objects.

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, Instruction as W, ValType};

use crate::wasm::{
    archive_runtime::{Import, servlet_request_origin as abi},
    bytecode::{
        arrays::ARRAY_HEAP,
        exceptions::{Builtin, PAYLOAD},
        link::{Linker, NULL_REF},
    },
};

use super::{
    Class,
    emit::{cast, get},
};

pub(super) const CONNECTION: &str = "()Ljakarta/servlet/ServletConnection;";

#[derive(Clone, Copy)]
pub(super) enum Method {
    Id,
    ProtocolId,
    Connection,
}

impl Method {
    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        const CACHED: u32 = 1;
        let selector = match self {
            Self::Id => abi::REQUEST_ID_SLOT,
            Self::ProtocolId => abi::PROTOCOL_REQUEST_ID_SLOT,
            Self::Connection => abi::CONNECTION_SLOT,
        };
        let cache = linker.import(Import::ServletRequestIdentity);
        code.extend(get(class, 0, 0));
        code.extend([
            W::I32Const(selector),
            W::RefNull(NULL_REF),
            W::Call(cache),
            W::LocalTee(CACHED),
            W::RefIsNull,
            W::If(BlockType::Result(PAYLOAD)),
        ]);
        code.extend(get(class, 0, 0));
        code.push(W::I32Const(selector));
        let chars = linker.classes.load("[C")?;
        let string = linker.runtime_string();
        let text = linker.import(Import::ServletText);
        let empty = matches!(self, Self::ProtocolId).then(|| linker.string_literal(&[]).1);
        let mut load_text = |field| {
            code.extend(get(class, 0, 0));
            code.extend([
                W::I32Const(field),
                W::RefNull(ARRAY_HEAP),
                linker.array_template(chars),
                W::Call(text),
            ]);
            if let Some(empty) = empty {
                code.extend([
                    W::LocalTee(CACHED),
                    cast(chars),
                    W::ArrayLen,
                    W::I32Eqz,
                    W::If(BlockType::Result(PAYLOAD)),
                    W::Call(empty),
                    W::Else,
                    W::LocalGet(CACHED),
                    cast(chars),
                    W::StructNew(string),
                    W::End,
                ]);
            } else {
                code.push(W::StructNew(string));
            }
        };
        match self {
            Self::Id => load_text(abi::REQUEST_ID),
            Self::ProtocolId => load_text(abi::PROTOCOL_REQUEST_ID),
            Self::Connection => {
                load_text(abi::CONNECTION_ID);
                load_text(abi::CONNECTION_PROTOCOL);
                let connection = linker.builtin_instance(Builtin::Servlet(Class::ConnectionImpl));
                code.extend(get(class, 0, 0));
                code.extend([
                    W::I32Const(abi::SECURE),
                    W::Call(linker.import(Import::ServletRequestPort)),
                    W::StructNew(connection),
                ]);
            }
        }
        code.extend([W::Call(cache), W::Else, W::LocalGet(CACHED), W::End]);
        Ok(vec![PAYLOAD])
    }
}
