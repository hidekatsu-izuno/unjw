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
        caller: bool,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        let mut locals = vec![PAYLOAD];
        let argument = u32::from(!system);
        let text = argument + 1 + u32::from(caller);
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

        if caller && matches!(self, Self::LoadName) {
            // Reuse the result locals for the loader, its path and the operation.
            lookup(argument, text, text + 1, linker, code)?;
        }
        code.extend(standard::text(argument, string, chars));
        code.extend([
            if caller && matches!(self, Self::LoadName) {
                W::LocalGet(text + 1)
            } else {
                W::I32Const(match self {
                    Self::LoadPath => abi::LOAD_PATH,
                    Self::LoadName => abi::LOAD_NAME,
                    Self::MapName => abi::MAP_NAME,
                })
            },
            W::I32Const(i32::from(release)),
        ]);
        #[cfg(feature = "native-access")]
        if caller {
            code.extend([
                W::LocalGet(argument + 1),
                W::Call(linker.native_loader_id()),
            ]);
        } else {
            code.push(W::I32Const(unjw_native_access::LOADER));
        }
        #[cfg(not(feature = "native-access"))]
        code.push(W::I32Const(-1));
        code.extend([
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

#[cfg(feature = "native-access")]
pub(in crate::wasm::bytecode) fn load_from<R: Read + Seek>(
    system: bool,
    named: bool,
    linker: &mut Linker<R>,
) -> Result<Body> {
    let mut code = Vec::new();
    let operation = if named {
        Operation::LoadName
    } else {
        Operation::LoadPath
    };
    let locals = operation.emit(system, true, linker, &mut code)?;
    code.push(W::End);
    Ok(Body::new(locals, code))
}

fn lookup<R: Read + Seek>(
    name: u32,
    scratch: u32,
    operation: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let loader = linker.classes.load_builtin(Builtin::ClassLoader);
    let find = documents::virtual_call_from(
        loader,
        Builtin::ClassLoader,
        "findLibrary",
        MAPPED_NAME,
        linker,
    )?;
    let get_loader = documents::virtual_call(
        Builtin::Class,
        "getClassLoader",
        "()Ljava/lang/ClassLoader;",
        linker,
    )?;
    let index = documents::virtual_call(Builtin::String, "indexOf", "(I)I", linker)?;
    code.extend([
        W::I32Const(abi::LOAD_NAME),
        W::LocalSet(operation),
        W::Block(BlockType::Empty),
        // Let the ordinary name validation reject a separator before any
        // application callback. A bootstrap caller has no loader to consult.
        W::LocalGet(name),
        W::I32Const(i32::from(
            crate::wasm::archive_runtime::filesystem::SEPARATOR,
        )),
        W::Call(index),
        W::I32Const(0),
        W::I32GeS,
        W::BrIf(0),
        W::LocalGet(name + 1),
        W::Call(get_loader),
        W::LocalTee(scratch),
        W::RefIsNull,
        W::BrIf(0),
        W::LocalGet(scratch),
        W::LocalGet(name),
        W::Call(find),
        W::LocalTee(scratch),
        W::RefIsNull,
        W::BrIf(0),
        W::LocalGet(scratch),
        W::LocalSet(name),
        W::I32Const(abi::LOAD_FROM_LOADER),
        W::LocalSet(operation),
        W::End,
    ]);
    Ok(())
}
