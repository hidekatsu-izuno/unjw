//! Private JAR handles owned by URLClassLoader stream requests.

use super::*;
use crate::wasm::bytecode::{exceptions::TAG, zip_reader};

const WEAK: Builtin = Builtin::Collections(collections::Class::WeakHashMap);
const SET: Builtin = Builtin::Collections(collections::Class::Set);
const ITERATOR: Builtin = Builtin::Collections(collections::Class::Iterator);
const ZIP: Builtin = Builtin::ZipReader(zip_reader::Class::File);
const JAR_CONNECTION: Builtin = Builtin::JarUrlConnection;
const CLOSEABLES: u32 = super::BASE + 2;

pub(super) const GET: &str = "(Ljava/lang/String;)Ljava/io/InputStream;";
const INPUT: &str = "()Ljava/io/InputStream;";

pub(super) fn get<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const URL: u32 = 2;
    const CONNECTION: u32 = 3;
    const STREAM: u32 = 4;
    const OWNED: u32 = 5;
    const MAP: u32 = 6;
    const ERROR: u32 = 7;
    const ENTRY: u32 = 8;

    nonnull(1, linker, code);
    code.extend([
        W::LocalGet(0),
        W::LocalGet(1),
        W::Call(virtual_call(
            Builtin::ClassLoader,
            "getResource",
            RESOURCE,
            linker,
        )?),
        W::LocalTee(URL),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::RefNull(NULL_REF),
        W::Return,
        W::End,
    ]);

    exceptions::open_catch(code);
    // Directory snapshots and declaration-only class resources have no
    // backing JarFile. Open these indexed URLs directly, preserving their
    // resource bytes and keeping bootstrap jrt streams independent.
    super::super::url::is_zip_resource(URL, ENTRY, linker, code)?;
    code.extend([
        W::I32Eqz,
        W::LocalGet(ENTRY),
        W::I32Const(0),
        W::I32GeS,
        W::I32And,
        W::If(BlockType::Empty),
        W::LocalGet(URL),
        W::Call(virtual_call(Builtin::Url, "openStream", INPUT, linker)?),
        W::LocalSet(STREAM),
        W::LocalGet(URL),
        W::Call(virtual_call(Builtin::Url, "getProtocol", STRING, linker)?),
        W::Call(concat::word("jar", linker)),
        W::Call(linker.string_equals()),
        W::If(BlockType::Empty),
        W::LocalGet(STREAM),
        W::LocalSet(OWNED),
        W::End,
        W::Else,
        W::LocalGet(URL),
        W::Call(virtual_call(
            Builtin::Url,
            "openConnection",
            "()Ljava/net/URLConnection;",
            linker,
        )?),
        W::LocalTee(CONNECTION),
        W::RefTestNonNull(HeapType::Concrete(
            linker.classes.load_builtin(JAR_CONNECTION),
        )),
        W::If(BlockType::Empty),
        W::LocalGet(CONNECTION),
        W::I32Const(0),
        W::Call(virtual_call(Builtin::UrlConnection, "setUseCaches", "(Z)V", linker)?),
        W::End,
        W::LocalGet(CONNECTION),
        W::Call(virtual_call(
            Builtin::UrlConnection,
            "getInputStream",
            INPUT,
            linker,
        )?),
        W::LocalSet(STREAM),
        W::LocalGet(CONNECTION),
        W::RefTestNonNull(HeapType::Concrete(
            linker.classes.load_builtin(JAR_CONNECTION),
        )),
        W::If(BlockType::Empty),
        W::LocalGet(CONNECTION),
        W::Call(virtual_call(
            JAR_CONNECTION,
            "getJarFile",
            "()Ljava/util/jar/JarFile;",
            linker,
        )?),
        W::LocalSet(OWNED),
        W::Else,
        W::LocalGet(CONNECTION),
        W::RefTestNonNull(HeapType::Concrete(
            linker.classes.load_builtin(Builtin::FileUrlConnection),
        )),
        W::If(BlockType::Empty),
        W::LocalGet(STREAM),
        W::LocalSet(OWNED),
        W::End,
        W::End,
        W::End,
    ]);

    let weak = linker.builtin_instance(WEAK);
    let ctor = constructor(class, WEAK, "()V", weak, linker)?;
    code.extend([
        W::LocalGet(OWNED),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    field(class, CLOSEABLES, 0, code);
    code.extend([
        W::LocalTee(MAP),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::StructNewDefault(weak),
        W::LocalTee(MAP),
        W::Call(ctor),
    ]);
    store(class, CLOSEABLES, W::LocalGet(MAP), code);
    code.extend([
        W::End,
        W::LocalGet(MAP),
        W::LocalGet(OWNED),
        W::RefNull(NULL_REF),
        W::Call(virtual_call(
            WEAK,
            "put",
            "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
            linker,
        )?),
        W::Drop,
        W::End,
        W::LocalGet(STREAM),
        W::Return,
    ]);
    exceptions::close_catch(code);
    code.extend([
        W::LocalTee(ERROR),
        W::RefTestNonNull(HeapType::Concrete(linker.exception(Builtin::IOException))),
        W::If(BlockType::Empty),
        W::RefNull(NULL_REF),
        W::Return,
        W::End,
        W::LocalGet(ERROR),
        W::Throw(TAG),
    ]);
    Ok(vec![
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        ValType::I32,
    ])
}

pub(super) fn close<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const ITER: u32 = 1;
    const ITEM: u32 = 2;

    store(class, CLOSED, W::I32Const(1), code);
    field(class, CLOSEABLES, 0, code);
    code.extend([
        W::LocalTee(ITER),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::Return,
        W::End,
    ]);
    store(class, CLOSEABLES, W::RefNull(NULL_REF), code);
    // close() can be compiled in a separate dispatch image from the one
    // that populated CLOSEABLES. Keep the map and all possible key types
    // reachable even when that image never calls getResourceAsStream().
    linker.builtin_instance(WEAK);
    linker.builtin_instance(Builtin::ZipReader(zip_reader::Class::JarFile));
    linker.builtin_instance(Builtin::ArchiveInputStream);
    linker.builtin_instance(Builtin::BufferedInputStream);
    let zip = linker.classes.load_builtin(ZIP);
    code.extend([
        W::LocalGet(ITER),
        W::Call(virtual_call(WEAK, "keySet", "()Ljava/util/Set;", linker)?),
        W::Call(virtual_call(
            SET,
            "iterator",
            "()Ljava/util/Iterator;",
            linker,
        )?),
        W::LocalSet(ITER),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(ITER),
        W::Call(virtual_call(ITERATOR, "hasNext", "()Z", linker)?),
        W::I32Eqz,
        W::BrIf(1),
        W::LocalGet(ITER),
        W::Call(virtual_call(
            ITERATOR,
            "next",
            "()Ljava/lang/Object;",
            linker,
        )?),
        W::LocalTee(ITEM),
        W::RefTestNonNull(HeapType::Concrete(zip)),
        W::If(BlockType::Empty),
        W::LocalGet(ITEM),
        W::Call(virtual_call(ZIP, "close", "()V", linker)?),
        W::Else,
        W::LocalGet(ITEM),
        W::Call(virtual_call(Builtin::InputStream, "close", "()V", linker)?),
        W::End,
        W::Br(0),
        W::End,
        W::End,
    ]);
    Ok(vec![PAYLOAD; 2])
}
