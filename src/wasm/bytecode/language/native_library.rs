//! Java's native-library entry points on the archive binding runtime.

use super::super::{concat, documents};
use super::*;
use crate::wasm::archive_runtime::native_library as abi;

pub(super) const NAME: &str = "(Ljava/lang/String;)V";
pub(super) const MAPPED_NAME: &str = "(Ljava/lang/String;)Ljava/lang/String;";

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Operation {
    LoadPath,
    LoadName,
    MapName,
}

impl Operation {
    pub(super) fn emit<R: Read + Seek>(
        self,
        system: bool,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        let mut locals = vec![PAYLOAD];
        let argument = u32::from(!system);
        let text = argument + 1;
        let release = linker.classes.target_release();
        if !system {
            documents::nonnull(0, linker, code);
        }
        let string = linker.runtime_string();
        let chars = linker.classes.load("[C")?;

        code.extend([W::LocalGet(argument), W::RefIsNull, W::If(BlockType::Empty)]);
        let npe = linker.exception(Builtin::NullPointerException);
        match (self, release) {
            (Self::LoadName, 17) => exceptions::throw_new_with_message(
                npe,
                W::Call(concat::word(
                    "Cannot invoke \"String.indexOf(int)\" because \"<parameter2>\" is null",
                    linker,
                )),
                code,
            ),
            (Self::LoadName, 21..) => exceptions::throw_new_with_message(
                npe,
                W::Call(concat::word(
                    "Cannot invoke \"String.indexOf(int)\" because \"libname\" is null",
                    linker,
                )),
                code,
            ),
            _ => code.extend(exceptions::throw_new(npe)),
        }
        code.push(W::End);

        code.extend(standard::text(argument, string, chars));
        code.extend([
            W::I32Const(match self {
                Self::LoadPath => abi::LOAD_PATH,
                Self::LoadName => abi::LOAD_NAME,
                Self::MapName => abi::MAP_NAME,
            }),
            W::I32Const(i32::from(release)),
            W::Call(linker.import(Import::NativeLibrary)),
            W::StructNew(string),
            W::LocalSet(text),
        ]);
        if cfg!(feature = "native-access") && !matches!(self, Self::MapName) {
            locals.push(ValType::I32);
            code.extend([
                W::LocalTee(text + 1),
                W::I32Const(abi::MAPPED),
                W::I32Eq,
                W::If(BlockType::Empty),
                W::Return,
                W::End,
                W::LocalGet(text + 1),
            ]);
        }
        code.extend([
            W::I32Const(abi::BAD_NAME),
            W::I32Eq,
            W::If(BlockType::Empty),
        ]);
        exceptions::throw_new_with_message(
            linker.exception(Builtin::IllegalArgumentException),
            W::LocalGet(text),
            code,
        );
        code.push(W::End);
        if matches!(self, Self::MapName) {
            code.push(W::LocalGet(text));
        } else {
            exceptions::throw_new_with_message(
                linker.exception(Builtin::UnsatisfiedLinkError),
                W::LocalGet(text),
                code,
            );
        }
        Ok(locals)
    }
}
