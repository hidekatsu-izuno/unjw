//! Request URL and transport metadata exposed through the Servlet API.

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{Instruction as W, ValType};

use crate::{
    java::classfile::MethodRef,
    wasm::{
        archive_runtime::{Import, servlet_request_origin as abi},
        bytecode::{
            arrays::ARRAY_HEAP,
            exceptions::{Builtin, PAYLOAD},
            link::Linker,
        },
    },
};

use super::emit::get;

#[derive(Clone, Copy)]
pub(super) enum Method {
    Url,
    Number(i32),
}

impl Method {
    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        match self {
            Self::Number(field) => {
                code.extend(get(class, 0, 0));
                code.extend([
                    W::I32Const(field),
                    W::Call(linker.import(Import::ServletRequestPort)),
                ]);
                Ok(Vec::new())
            }
            Self::Url => {
                let chars = linker.classes.load("[C")?;
                let string = linker.runtime_string();
                let buffer = linker.builtin_instance(Builtin::StringBuffer);
                let buffer_class = linker.classes.load_builtin(Builtin::StringBuffer);
                let init = linker
                    .construct(
                        class,
                        &MethodRef {
                            class: "java/lang/StringBuffer".into(),
                            name: "<init>".into(),
                            descriptor: "(Ljava/lang/String;)V".into(),
                        },
                        buffer_class,
                        buffer_class,
                    )?
                    .expect("StringBuffer constructor");
                code.extend([W::StructNewDefault(buffer), W::LocalTee(1)]);
                code.extend(get(class, 0, 0));
                code.extend([
                    W::I32Const(abi::REQUEST_URL),
                    W::RefNull(ARRAY_HEAP),
                    linker.array_template(chars),
                    W::Call(linker.import(Import::ServletText)),
                    W::StructNew(string),
                    W::Call(init),
                    W::LocalGet(1),
                ]);
                Ok(vec![PAYLOAD])
            }
        }
    }
}
