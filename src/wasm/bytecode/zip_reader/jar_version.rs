//! JarFile archive options and logical multi-release lookup.

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, Instruction as W, ValType};

use crate::{
    java::classfile::{FINAL, MethodRef, PUBLIC, STATIC},
    wasm::archive_runtime::{Import, jar_manifest::BOOT_NESTED_LOOKUP},
};

use super::super::{
    Value,
    boxing::Primitive,
    concat::word,
    documents::{cast, field, nonnull, virtual_call},
    exceptions::{self, PAYLOAD, TAG},
    instant::static_call,
    language,
    link::NULL_REF,
    standard,
};
use super::{Builtin, Class, Linker, file, jar, set};

mod signed;

const JAR: Builtin = Builtin::ZipReader(Class::JarFile);
const ZIP: Builtin = Builtin::ZipReader(Class::File);
const JAR_ENTRY: Builtin = Builtin::ZipReader(Class::JarEntry);
const MANIFEST: Builtin = Builtin::ZipReader(Class::Manifest);
const ATTRIBUTES: Builtin = Builtin::ZipReader(Class::Attributes);
const VERSION: Builtin = Builtin::Language(language::Class::RuntimeVersion);
const VERSION_TYPE: &str = "()Ljava/lang/Runtime$Version;";
const INIT_VERSION: &str = "(Ljava/io/File;ZILjava/lang/Runtime$Version;)V";
const STREAM: &str = "(Ljava/util/zip/ZipEntry;)Ljava/io/InputStream;";
const FIND: &str = "(Ljava/lang/String;)Ljava/util/zip/ZipEntry;";
const FIND_JAR: &str = "(Ljava/lang/String;)Ljava/util/jar/JarEntry;";
const MANIFEST_TYPE: &str = "()Ljava/util/jar/Manifest;";
const STRING: &str = "()Ljava/lang/String;";
const FEATURE: &str = "()I";
const ENABLE_MR: &str = "jdk.util.jar.enableMultiRelease";
const JAR_VERSION: &str = "jdk.util.jar.version";

pub(super) const VERIFY: u32 = jar::CACHED_MANIFEST + 1;
pub(in crate::wasm::bytecode) const CONFIGURED_VERSION: u32 = VERIFY + 1;
const MULTI_RELEASE: u32 = VERIFY + 2;
const NOT_MULTI_RELEASE: i32 = 1;
const MULTI_RELEASE_ENABLED: i32 = 2;

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Init(Constructor),
    Version(bool),
    GetVersion,
    MultiRelease,
    JarEntry,
    Stream,
    Name(bool),
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Constructor {
    Path,
    PathVerify,
    File,
    FileVerify,
    FileMode,
    FileVersion,
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (Class::JarFile, "<init>", "(Ljava/lang/String;)V") => Self::Init(Constructor::Path),
        (Class::JarFile, "<init>", "(Ljava/lang/String;Z)V") => Self::Init(Constructor::PathVerify),
        (Class::JarFile, "<init>", "(Ljava/io/File;)V") => Self::Init(Constructor::File),
        (Class::JarFile, "<init>", "(Ljava/io/File;Z)V") => Self::Init(Constructor::FileVerify),
        (Class::JarFile, "<init>", "(Ljava/io/File;ZI)V") => Self::Init(Constructor::FileMode),
        (Class::JarFile, "<init>", INIT_VERSION) => Self::Init(Constructor::FileVersion),
        (Class::JarFile, "baseVersion" | "runtimeVersion", VERSION_TYPE) => Self::Version(name == "runtimeVersion"),
        (Class::JarFile, "getVersion", VERSION_TYPE) => Self::GetVersion,
        (Class::JarFile, "isMultiRelease", "()Z") => Self::MultiRelease,
        (Class::JarFile, "getJarEntry", FIND_JAR) => Self::JarEntry,
        (Class::JarFile, "getInputStream", STREAM) => Self::Stream,
        (Class::JarEntry, "getName" | "getRealName", STRING) => Self::Name(name == "getRealName"),
    }

    pub(super) fn since(self) -> u16 {
        match self {
            Self::Init(Constructor::FileVersion)
            | Self::Version(_)
            | Self::GetVersion
            | Self::MultiRelease => 9,
            Self::Name(true) => 10,
            _ => 8,
        }
    }

    pub(super) fn flags(self) -> u16 {
        PUBLIC
            | match self {
                Self::Version(_) => STATIC,
                Self::GetVersion | Self::MultiRelease => FINAL,
                _ => 0,
            }
    }

    pub(super) fn throws_io(self) -> bool {
        matches!(self, Self::Init(_) | Self::Stream)
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        match self {
            Self::Init(ctor) => initialize(class, ctor, linker, code),
            Self::Version(runtime) => version(class, runtime, linker, code),
            Self::GetVersion => {
                // Boot's nested JarFile delegates the final getVersion() to
                // the base JarFile, even when lookup uses the runtime version.
                field(class, jar::URL_FILE, 0, code);
                code.extend([
                    W::I32Const(1),
                    W::I32GtU,
                    W::If(BlockType::Empty),
                    W::Call(static_call(
                        class,
                        JAR,
                        "baseVersion",
                        VERSION_TYPE,
                        linker,
                    )?),
                    W::Return,
                    W::End,
                    W::LocalGet(0),
                    W::Call(virtual_call(JAR, "isMultiRelease", "()Z", linker)?),
                    W::If(BlockType::Result(PAYLOAD)),
                ]);
                field(class, CONFIGURED_VERSION, 0, code);
                code.extend([
                    W::LocalTee(1),
                    W::RefIsNull,
                    W::If(BlockType::Result(PAYLOAD)),
                    W::Call(static_call(
                        class,
                        JAR,
                        "baseVersion",
                        VERSION_TYPE,
                        linker,
                    )?),
                    W::Else,
                    W::LocalGet(1),
                    W::End,
                    W::Else,
                    W::Call(static_call(
                        class,
                        JAR,
                        "baseVersion",
                        VERSION_TYPE,
                        linker,
                    )?),
                    W::End,
                ]);
                Ok(vec![PAYLOAD])
            }
            Self::MultiRelease => multi_release(class, linker, code),
            Self::JarEntry => {
                code.extend([
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::Call(virtual_call(JAR, "getEntry", FIND, linker)?),
                ]);
                let entry = linker.classes.load_builtin(JAR_ENTRY);
                linker.checked_cast(entry, 2, code);
                Ok(vec![PAYLOAD])
            }
            Self::Stream => {
                nonnull(1, linker, code);
                file::ensure_open(class, 0, linker, code);
                field(class, VERIFY, 0, code);
                code.push(W::If(BlockType::Empty));
                scan_signatures(class, 0, 2, linker, code);
                code.push(W::If(BlockType::Empty));
                signed::stream(class, linker, code)?;
                code.extend([
                    W::End,
                    W::End,
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::Call(raw_stream(class, linker)?),
                ]);
                Ok(vec![
                    ValType::I32,
                    ValType::Ref(wasm_encoder::RefType::EXTERNREF),
                ])
            }
            Self::Name(real) => {
                if !real {
                    field(class, jar::LOGICAL_NAME, 0, code);
                    code.extend([
                        W::LocalTee(1),
                        W::RefIsNull,
                        W::I32Eqz,
                        W::If(BlockType::Empty),
                        W::LocalGet(1),
                        W::Return,
                        W::End,
                    ]);
                }
                field(class, super::entry::NAME, 0, code);
                Ok(if real { vec![] } else { vec![PAYLOAD] })
            }
        }
    }
}

pub(super) fn scan_signatures<R: Read + Seek>(
    class: u32,
    jar: u32,
    scratch: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    file::jar_info(class, jar, code, linker);
    code.extend([
        W::LocalSet(scratch),
        W::Drop,
        W::LocalGet(scratch),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    set(class, jar, VERIFY, [W::I32Const(0)], code);
    code.extend([W::End, W::LocalGet(scratch)]);
}

fn initialize<R: Read + Seek>(
    class: u32,
    ctor: Constructor,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    use Constructor::*;
    let (first_local, file, mode, verify) = match ctor {
        Path => (2, false, None, W::I32Const(1)),
        PathVerify => (3, false, None, W::LocalGet(2)),
        File => (2, true, None, W::I32Const(1)),
        FileVerify => (3, true, None, W::LocalGet(2)),
        FileMode => (4, true, Some(3), W::LocalGet(2)),
        FileVersion => (5, true, Some(3), W::LocalGet(2)),
    };
    let locals = file::open(class, file, mode, None, first_local, linker, code)?;
    set(class, 0, VERIFY, [verify], code);
    if linker.classes.target_release() == 8 {
        return Ok(locals);
    }

    // The constructor canonicalizes the supplied feature number, keeping no build suffix.
    let runtime = static_call(class, JAR, "runtimeVersion", VERSION_TYPE, linker)?;
    let base = static_call(class, JAR, "baseVersion", VERSION_TYPE, linker)?;
    let parse = static_call(
        class,
        VERSION,
        "parse",
        "(Ljava/lang/String;)Ljava/lang/Runtime$Version;",
        linker,
    )?;
    let integer = static_call(
        class,
        Builtin::Wrapper(Primitive::Int),
        "toString",
        "(I)Ljava/lang/String;",
        linker,
    )?;
    let feature = virtual_call(VERSION, "feature", FEATURE, linker)?;
    let selected = first_local + 3;
    let feature_number = first_local + 2;
    if matches!(ctor, FileVersion) {
        nonnull(4, linker, code);
        code.extend([W::LocalGet(4), W::Call(feature)]);
    } else {
        code.push(W::I32Const(8));
    }
    code.push(W::LocalSet(feature_number));
    same_property("force", linker, code)?;
    code.extend([
        W::Call(runtime),
        W::LocalTee(selected),
        W::Call(feature),
        W::LocalGet(feature_number),
        W::I32Eq,
        W::I32Or,
        W::If(BlockType::Result(PAYLOAD)),
        W::LocalGet(selected),
        W::Else,
        W::LocalGet(feature_number),
        W::I32Const(8),
        W::I32LeS,
        W::If(BlockType::Result(PAYLOAD)),
        W::Call(base),
        W::Else,
        W::LocalGet(feature_number),
        W::Call(integer),
        W::Call(parse),
        W::End,
        W::End,
        W::LocalSet(selected),
    ]);
    set(class, 0, CONFIGURED_VERSION, [W::LocalGet(selected)], code);
    Ok(locals)
}

// Resolve the configured view once per connection, independently of the
// number of archives in the deployment. A null version selects the base.
pub(in crate::wasm::bytecode) fn url_version<R: Read + Seek>(
    caller: u32,
    runtime_flag: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.push(W::LocalGet(runtime_flag));
    same_property("force", linker, code)?;
    code.extend([
        W::I32Or,
        W::If(BlockType::Result(PAYLOAD)),
        W::Call(static_call(
            caller,
            JAR,
            "runtimeVersion",
            VERSION_TYPE,
            linker,
        )?),
        W::Else,
        W::RefNull(NULL_REF),
        W::End,
    ]);
    Ok(())
}

fn version<R: Read + Seek>(
    class: u32,
    runtime: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let version = linker.classes.load_builtin(VERSION);
    let key = if runtime {
        "java/util/jar/JarFile/runtimeVersion"
    } else {
        "java/util/jar/JarFile/baseVersion"
    };
    let cache = linker.builtin_global(key, Value::Ref(version));
    let integer = static_call(
        class,
        Builtin::Wrapper(Primitive::Int),
        "toString",
        "(I)Ljava/lang/String;",
        linker,
    )?;
    let parse = static_call(
        class,
        VERSION,
        "parse",
        "(Ljava/lang/String;)Ljava/lang/Runtime$Version;",
        linker,
    )?;
    code.extend([W::GlobalGet(cache), W::RefIsNull, W::If(BlockType::Empty)]);
    if runtime {
        let parse_int = static_call(
            class,
            Builtin::Wrapper(Primitive::Int),
            "parseInt",
            "(Ljava/lang/String;)I",
            linker,
        )?;
        let target = i32::from(linker.classes.target_release());
        standard::startup_property(JAR_VERSION, linker, code)?;
        code.extend([
            W::LocalTee(0),
            W::RefIsNull,
            W::If(BlockType::Result(ValType::I32)),
            W::I32Const(target),
            W::Else,
            W::LocalGet(0),
            W::Call(parse_int),
            W::LocalTee(1),
            W::I32Const(target),
            W::I32GtS,
            W::If(BlockType::Result(ValType::I32)),
            W::I32Const(target),
            W::Else,
            W::LocalGet(1),
            W::I32Const(8),
            W::LocalGet(1),
            W::I32Const(8),
            W::I32GeS,
            W::Select,
            W::End,
            W::End,
            W::Call(integer),
        ]);
    } else {
        code.push(W::Call(word("8", linker)));
    }
    code.extend([
        W::Call(parse),
        cast(version),
        W::GlobalSet(cache),
        W::End,
        W::GlobalGet(cache),
    ]);
    Ok(if runtime {
        vec![PAYLOAD, ValType::I32]
    } else {
        vec![]
    })
}

fn multi_release<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const SAVED_MANIFEST: u32 = 3;
    field(class, MULTI_RELEASE, 0, code);
    code.extend([
        W::LocalTee(1),
        W::If(BlockType::Empty),
        W::LocalGet(1),
        W::I32Const(MULTI_RELEASE_ENABLED),
        W::I32Eq,
        W::Return,
        W::End,
    ]);
    same_property("false", linker, code)?;
    code.extend([W::If(BlockType::Empty), W::I32Const(0), W::Return, W::End]);
    // The final JarFile method inspects the containing deployment.
    if linker.classes.separate_application_loader() {
        field(class, jar::URL_FILE, 0, code);
        code.extend([W::I32Const(1), W::I32GtU, W::If(BlockType::Empty)]);
        field(class, jar::URL_FILE, 0, code);
        code.extend([W::I32Const(3), W::I32ShrU, W::Return, W::End]);
    }
    let manifest = linker.classes.load_builtin(JAR);
    let get_manifest = MethodRef {
        class: JAR.name().into(),
        name: "getManifest".into(),
        descriptor: MANIFEST_TYPE.into(),
    };
    let get_manifest = linker.special_call(manifest, &get_manifest, false)?.0;
    // Archive flags use the original bytes. Preserve the separate cache for the application's
    // manifest and lazy signer metadata.
    field(class, jar::CACHED_MANIFEST, 0, code);
    code.push(W::LocalSet(SAVED_MANIFEST));
    set(class, 0, jar::CACHED_MANIFEST, [W::RefNull(NULL_REF)], code);
    code.push(W::Block(BlockType::Empty));
    exceptions::open_catch(code);
    code.extend([
        W::LocalGet(0),
        W::Call(get_manifest),
        W::LocalSet(2),
        W::Br(2),
    ]);
    exceptions::close_catch(code);
    code.push(W::LocalSet(2));
    set(
        class,
        0,
        jar::CACHED_MANIFEST,
        [W::LocalGet(SAVED_MANIFEST)],
        code,
    );
    code.push(W::LocalGet(2));
    let io = linker.exception(Builtin::IOException);
    linker.type_test(io, code);
    code.extend([
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::Return,
        W::End,
        W::LocalGet(2),
        W::Throw(TAG),
        W::End,
    ]);
    set(
        class,
        0,
        jar::CACHED_MANIFEST,
        [W::LocalGet(SAVED_MANIFEST)],
        code,
    );

    let main = virtual_call(
        MANIFEST,
        "getMainAttributes",
        "()Ljava/util/jar/Attributes;",
        linker,
    )?;
    let attr = virtual_call(
        ATTRIBUTES,
        "getValue",
        "(Ljava/lang/String;)Ljava/lang/String;",
        linker,
    )?;
    let equals = virtual_call(
        Builtin::String,
        "equalsIgnoreCase",
        "(Ljava/lang/String;)Z",
        linker,
    )?;
    code.extend([
        W::I32Const(NOT_MULTI_RELEASE),
        W::LocalSet(1),
        W::LocalGet(2),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::Call(word("true", linker)),
        W::LocalGet(2),
        W::Call(main),
        W::Call(word("Multi-Release", linker)),
        W::Call(attr),
        W::Call(equals),
        W::If(BlockType::Empty),
        W::I32Const(MULTI_RELEASE_ENABLED),
        W::LocalSet(1),
        W::End,
        W::End,
    ]);
    set(class, 0, MULTI_RELEASE, [W::LocalGet(1)], code);
    code.extend([W::LocalGet(1), W::I32Const(MULTI_RELEASE_ENABLED), W::I32Eq]);
    Ok(vec![ValType::I32, PAYLOAD, PAYLOAD])
}

// The launcher opens the application JAR before main. JarFile therefore
// captures its version and enablement before any application property writes.
fn same_property<R: Read + Seek>(
    expected: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let equals = virtual_call(Builtin::String, "equals", "(Ljava/lang/Object;)Z", linker)?;
    code.push(W::Call(word(expected, linker)));
    standard::startup_property(ENABLE_MR, linker, code)?;
    code.push(W::Call(equals));
    Ok(())
}

fn versioned_nested_jar(class: u32, code: &mut Vec<W<'static>>) {
    // The enclosing archive's multi-release flag is independent of the child.
    field(class, jar::URL_FILE, 0, code);
    code.extend([W::I32Const(7), W::I32And, W::I32Const(2), W::I32Eq]);
}

// NestedJarFile scans logical names up to the runtime version even for
// class directories and unversioned libraries. getJarEntry then resolves
// each name using that archive's own manifest. The first occurrence in
// the scan determines order, independently of the entry that supplies data.
pub(super) fn stream_feature<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let boot = linker.classes.separate_application_loader();
    if boot {
        field(class, jar::URL_FILE, 0, code);
        code.extend([
            W::I32Const(1),
            W::I32GtU,
            W::If(BlockType::Result(PAYLOAD)),
            W::Call(static_call(class, JAR, "runtimeVersion", VERSION_TYPE, linker)?),
            W::Else,
        ]);
    }
    code.extend([
        W::LocalGet(0),
        W::Call(virtual_call(JAR, "getVersion", VERSION_TYPE, linker)?),
    ]);
    if boot {
        code.push(W::End);
    }
    code.push(W::Call(virtual_call(VERSION, "feature", FEATURE, linker)?));
    Ok(())
}

fn lookup_feature<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    versioned_nested_jar(class, code);
    code.extend([
        W::If(BlockType::Result(PAYLOAD)),
    ]);
    field(class, CONFIGURED_VERSION, 0, code);
    code.extend([
        W::Else,
        W::LocalGet(0),
        W::Call(virtual_call(JAR, "getVersion", VERSION_TYPE, linker)?),
        W::End,
        W::Call(virtual_call(VERSION, "feature", FEATURE, linker)?),
    ]);
    Ok(())
}

pub(super) fn version_lookup<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let string = linker.classes.load_builtin(Builtin::String);
    let chars = linker.classes.load("[C")?;
    file::zip_handle(class, 0, code);
    code.extend(standard::text(1, string, chars));
    lookup_feature(class, linker, code)?;
    code.extend([
        W::I32Const(BOOT_NESTED_LOOKUP),
        W::I32Const(i32::from(linker.classes.target_release())),
    ]);
    versioned_nested_jar(class, code);
    code.extend([
        W::Select,
        W::Call(linker.import(Import::JarFileLookup)),
    ]);
    Ok(())
}

pub(super) fn raw_stream<R: Read + Seek>(class: u32, linker: &mut Linker<R>) -> Result<u32> {
    Ok(linker
        .special_call(
            class,
            &MethodRef {
                class: ZIP.name().into(),
                name: "getInputStream".into(),
                descriptor: STREAM.into(),
            },
            false,
        )?
        .0)
}
