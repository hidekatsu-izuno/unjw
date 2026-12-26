//! Files.probeContentType consults installed providers before the platform detector.

use super::*;
use crate::wasm::{
    archive_runtime::filesystem::path,
    bytecode::{resource, services},
};
use wasm_encoder::HeapType;

const DETECTOR: Builtin = Builtin::NioPath(FileTypeDetector);
const ITERATE: &str = "()Ljava/util/Iterator;";
const LOAD: &str = "(Ljava/lang/Class;Ljava/lang/ClassLoader;)Ljava/util/ServiceLoader;";

pub(super) fn probe<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const LIST: u32 = 1;
    const CURSOR: u32 = 2;
    const RESULT: u32 = 3;
    let list = Builtin::Collections(collections::Class::ArrayList);
    let iterator = Builtin::Collections(collections::Class::Iterator);
    let loader = Builtin::Services(services::Class::Loader);
    let cache = linker.filesystem_singleton(Singleton::FileTypeDetectors, list);
    let (class, init) = constructor(list, "()V", linker)?;
    let detector = linker.classes.load_builtin(DETECTOR);
    let has_next = virtual_call(iterator, "hasNext", BOOL, linker)?;
    let next = virtual_call(iterator, "next", "()Ljava/lang/Object;", linker)?;
    // Eagerly instantiate every provider in service order once, even if
    // the first detector recognizes this path.
    code.extend([
        W::GlobalGet(cache),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::StructNewDefault(class),
        W::LocalTee(LIST),
        W::Call(init),
        W::Call(linker.class_mirror(detector).1),
        W::Call(linker.loader(resource::SYSTEM)),
        W::Call(static_call(loader, "load", LOAD, linker)?),
        W::Call(virtual_call(loader, "iterator", ITERATE, linker)?),
        W::LocalSet(CURSOR),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(CURSOR),
        W::Call(has_next),
        W::I32Eqz,
        W::BrIf(1),
        W::LocalGet(CURSOR),
        W::Call(next),
        W::LocalSet(RESULT),
    ]);
    linker.publish_shared_object(RESULT, code);
    code.extend([
        W::LocalGet(LIST),
        W::LocalGet(RESULT),
        W::Call(virtual_call(list, "add", "(Ljava/lang/Object;)Z", linker)?),
        W::Drop,
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(LIST),
        W::GlobalSet(cache),
        W::End,
        W::GlobalGet(cache),
        W::Call(virtual_call(list, "iterator", ITERATE, linker)?),
        W::LocalSet(CURSOR),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(CURSOR),
        W::Call(has_next),
        W::I32Eqz,
        W::BrIf(1),
        W::LocalGet(CURSOR),
        W::Call(next),
        W::LocalGet(0),
        W::Call(virtual_call(DETECTOR, "probeContentType", PROBE, linker)?),
        W::LocalTee(RESULT),
        W::RefIsNull,
        W::BrIf(0),
        W::LocalGet(RESULT),
        W::Return,
        W::End,
        W::End,
        W::LocalGet(0),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    super::super::output::throw_message(
        Builtin::NullPointerException,
        "'file' is null",
        linker,
        code,
    );
    let string = linker.runtime_string();
    let chars = linker.classes.load("[C")?;
    code.push(W::End);
    let release = linker.classes.target_release();
    let unix = (release == 8).then(|| linker.classes.load_builtin(Builtin::NioPath(UnixPath)));
    if let Some(unix) = unix {
        // Only the default provider can supply a path for a host-side probe.
        code.extend([
            W::LocalGet(0),
            W::RefTestNonNull(HeapType::Concrete(unix)),
            W::If(BlockType::Result(PAYLOAD)),
        ]);
        code.extend(super::super::field(unix, 0, 0));
        code.push(W::Else);
    }
    code.extend([
        W::LocalGet(0),
        W::Call(virtual_call(
            Builtin::NioPath(Path),
            "getFileName",
            "()Ljava/nio/file/Path;",
            linker,
        )?),
        W::LocalTee(RESULT),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::RefNull(NULL_REF),
        W::Return,
        W::End,
        W::LocalGet(RESULT),
        W::Call(virtual_call(Builtin::Object, "toString", STRING, linker)?),
    ]);
    if unix.is_some() {
        code.push(W::End);
    }
    code.push(W::LocalTee(RESULT));
    code.extend(standard::backing(string, chars));
    code.extend([
        W::RefNull(HeapType::Concrete(chars)),
        W::I32Const(path::CONTENT_TYPE),
        W::I32Const(i32::from(release)),
    ]);
    if let Some(unix) = unix {
        code.extend([W::LocalGet(0), W::RefTestNonNull(HeapType::Concrete(unix))]);
    } else {
        code.push(W::I32Const(0));
    }
    code.extend([
        W::Call(linker.import(Import::NioPathText)),
        W::LocalTee(LIST),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
    ]);
    if release >= 11 {
        code.extend([
            W::LocalGet(RESULT),
            W::Call(static_call(
                Builtin::UrlConnection,
                "guessContentTypeFromName",
                "(Ljava/lang/String;)Ljava/lang/String;",
                linker,
            )?),
        ]);
    } else {
        code.push(W::RefNull(NULL_REF));
    }
    code.extend([
        W::Else,
        W::LocalGet(LIST),
        cast(chars),
        W::StructNew(string),
        W::End,
    ]);
    Ok(vec![PAYLOAD; 3])
}
