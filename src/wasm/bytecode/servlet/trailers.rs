//! Jakarta Servlet request trailer defaults and the binary transport binding.

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, Instruction as W, ValType};

use crate::{
    java::classfile::MethodRef,
    wasm::{
        archive_runtime::Import,
        bytecode::{
            collections,
            concat::word,
            exceptions::{self, Builtin, PAYLOAD},
            link::Linker,
        },
    },
};

use super::{
    emit::get,
    parameters::{empty_array, map_from_pairs},
};

#[derive(Clone, Copy)]
pub(super) enum Operation {
    DefaultReady,
    DefaultMap,
    Read,
}

impl Operation {
    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        match self {
            Self::DefaultReady => code.push(W::I32Const(1)),
            Self::DefaultMap => code.push(W::Call(linker.call(
                class,
                &MethodRef {
                    class: collections::Class::Collections.name().into(),
                    name: "emptyMap".into(),
                    descriptor: "()Ljava/util/Map;".into(),
                },
                false,
            )?)),
            Self::Read => {
                const ENTRIES: u32 = 1;
                let pairs = linker.classes.load("[Ljava/lang/Object;")?;
                let chars = linker.classes.load("[C")?;
                let string = linker.runtime_string();
                code.extend(get(class, 0, 0));
                code.extend([
                    empty_array(pairs),
                    W::StructNewDefault(string),
                    linker.array_template(chars),
                    W::Call(linker.import(Import::ServletRequestTrailers)),
                    W::LocalTee(ENTRIES),
                    W::RefIsNull,
                    W::If(BlockType::Empty),
                ]);
                let message = word("Request trailers are not ready", linker);
                exceptions::throw_new_with_message(
                    linker.exception(Builtin::IllegalStateException),
                    W::Call(message),
                    code,
                );
                code.push(W::End);
                map_from_pairs(pairs, ENTRIES, class, linker, code)?;
                return Ok(vec![PAYLOAD, PAYLOAD, ValType::I32]);
            }
        }
        Ok(Vec::new())
    }
}
