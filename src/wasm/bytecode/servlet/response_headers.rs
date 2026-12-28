//! Header queries and typed writes for HttpServletResponse.

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, Instruction as W, ValType};

use crate::{
    java::classfile::MethodRef,
    wasm::{
        archive_runtime::{Import, SERVLET_HEADER_INTEGER},
        bytecode::{
            arrays::ARRAY_HEAP,
            collections,
            exceptions::{Builtin, PAYLOAD},
            link::Linker,
        },
    },
};

use super::{
    emit::{cast, get},
    parameters::{empty_array, nullable_text},
};

#[derive(Clone, Copy)]
pub(super) enum Method {
    Contains,
    Names,
    Values,
    Number { append: bool, integer: bool },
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
        code.extend(get(class, 0, 0));
        match self {
            Self::Contains => {
                nullable_text(1, string, chars, code);
                code.push(W::Call(linker.import(Import::ServletContainsHeader)));
            }
            Self::Number { append, integer } => {
                nullable_text(1, string, chars, code);
                code.push(W::LocalGet(2));
                let mut mode = i32::from(append);
                if integer {
                    code.push(W::I64ExtendI32S);
                    mode |= SERVLET_HEADER_INTEGER;
                }
                code.extend([
                    W::I32Const(mode),
                    W::Call(linker.import(Import::ServletDateHeader)),
                ]);
            }
            Self::Names | Self::Values => {
                let names = matches!(self, Self::Names);
                let values = if names { 1 } else { 2 };
                let array = linker.classes.load("[Ljava/lang/Object;")?;
                code.push(W::I32Const(i32::from(names)));
                if names {
                    code.push(W::RefNull(ARRAY_HEAP));
                } else {
                    nullable_text(1, string, chars, code);
                }
                code.extend([
                    empty_array(array),
                    W::StructNewDefault(string),
                    linker.array_template(chars),
                    W::Call(linker.import(Import::ServletResponseHeaders)),
                    W::LocalSet(values),
                ]);
                let list =
                    linker.builtin_instance(Builtin::Collections(collections::Class::ArrayList));
                let new_list = [
                    W::I32Const(0),
                    W::LocalGet(values),
                    W::LocalGet(values),
                    cast(array),
                    W::ArrayLen,
                    W::StructNew(list),
                ];
                if names {
                    code.push(W::Drop);
                    code.extend(new_list);
                    return Ok(vec![PAYLOAD]);
                }
                let builtin = Builtin::Collections(collections::Class::LinkedHashSet);
                let set_class = linker.classes.load_builtin(builtin);
                let set = linker.builtin_instance(builtin);
                let init = linker
                    .construct(
                        class,
                        &MethodRef {
                            class: "java/util/LinkedHashSet".into(),
                            name: "<init>".into(),
                            descriptor: "(Ljava/util/Collection;)V".into(),
                        },
                        set_class,
                        set_class,
                    )?
                    .expect("LinkedHashSet constructor");
                let result = values + 1;
                code.push(W::If(BlockType::Result(PAYLOAD)));
                immutable_set(class, values, array, linker, code)?;
                code.extend([W::Else, W::StructNewDefault(set), W::LocalTee(result)]);
                code.extend(new_list);
                code.extend([W::Call(init), W::LocalGet(result), W::End]);
                return Ok(vec![PAYLOAD; 2]);
            }
        }
        Ok(vec![])
    }
}

fn immutable_set<R: Read + Seek>(
    class: u32,
    values: u32,
    array: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    if linker.classes.target_release() >= 9 {
        let factory = linker.call(
            class,
            &MethodRef {
                class: "java/util/Set".into(),
                name: "of".into(),
                descriptor: "([Ljava/lang/Object;)Ljava/util/Set;".into(),
            },
            true,
        )?;
        code.extend([W::LocalGet(values), W::Call(factory)]);
    } else {
        let empty = linker.call(
            class,
            &MethodRef {
                class: "java/util/Collections".into(),
                name: "emptySet".into(),
                descriptor: "()Ljava/util/Set;".into(),
            },
            false,
        )?;
        let singleton = linker.call(
            class,
            &MethodRef {
                class: "java/util/Collections".into(),
                name: "singleton".into(),
                descriptor: "(Ljava/lang/Object;)Ljava/util/Set;".into(),
            },
            false,
        )?;
        code.extend([
            W::LocalGet(values),
            cast(array),
            W::ArrayLen,
            W::I32Eqz,
            W::If(BlockType::Result(PAYLOAD)),
            W::Call(empty),
            W::Else,
            W::LocalGet(values),
            cast(array),
            W::I32Const(0),
            W::ArrayGet(array),
            W::Call(singleton),
            W::End,
        ]);
    }
    Ok(())
}
