//! Package definitions owned by an individual Java class loader.

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, HeapType, Instruction as W, ValType};

use crate::java::classfile::{FINAL, MethodRef, PROTECTED, PUBLIC};
use crate::wasm::archive_runtime::Import;
use crate::wasm::bytecode::{
    collections, concat,
    documents::{field, nonnull, virtual_call},
    language::{self, package},
    zip_reader,
};

use super::{
    Body, Builtin, LOADER_PACKAGES, LOADER_PARENT, Linker, NULL_REF, PAYLOAD, Signature, Value,
    class_map_call, class_map_constructor, ensure_class_map, exceptions, lookup,
};

type Class = Builtin;
const PACKAGE: Class = Builtin::Language(language::Class::Package);
const ARGUMENTS: &str = "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/net/URL;)Ljava/lang/Package;";
pub(super) const MANIFEST_ARGUMENTS: &str =
    "(Ljava/lang/String;Ljava/util/jar/Manifest;Ljava/net/URL;)Ljava/lang/Package;";
const BY_NAME: &str = "(Ljava/lang/String;)Ljava/lang/Package;";
const ALL: &str = "()[Ljava/lang/Package;";
const MANIFEST: Class = Builtin::ZipReader(zip_reader::Class::Manifest);
const ATTRIBUTES: Class = Builtin::ZipReader(zip_reader::Class::Attributes);

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
pub(in crate::wasm::bytecode) enum CallerQuery {
    Find,
    List,
}

impl CallerQuery {
    fn descriptor(self) -> &'static str {
        match self {
            Self::Find => BY_NAME,
            Self::List => ALL,
        }
    }

    pub(in crate::wasm::bytecode) fn for_caller<R: Read + Seek>(
        self,
        scope: u8,
        linker: &mut Linker<R>,
    ) -> Result<(Signature, Body)> {
        let signature = linker.signature(self.descriptor())?;
        let mut code = Vec::new();
        let target = if scope == 0 {
            code.push(W::RefNull(NULL_REF));
            linker.bootstrap_package_query(self)
        } else {
            code.push(W::Call(linker.loader(scope)));
            let name = match self {
                Self::Find => "getPackage",
                Self::List => "getPackages",
            };
            let class = linker.classes.load_builtin(Builtin::ClassLoader);
            super::loader_method(linker, class, name, self.descriptor())?
        };
        code.extend((0..signature.params.len() as u32).map(W::LocalGet));
        code.extend([W::Call(target), W::End]);
        Ok((signature, Body::new([], code)))
    }

    pub(in crate::wasm::bytecode) fn bootstrap<R: Read + Seek>(
        self,
        linker: &mut Linker<R>,
    ) -> Result<(Signature, Body)> {
        let mut signature = linker.signature(self.descriptor())?;
        signature.params.insert(
            0,
            Value::Ref(linker.classes.load_builtin(Builtin::ClassLoader)),
        );
        let mut code = Vec::new();
        let locals = match self {
            Self::Find => find(false, linker, &mut code)?,
            Self::List => list(linker, &mut code)?,
        };
        code.push(W::End);
        Ok((signature, Body::new(locals, code)))
    }
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Define,
    DefineManifest,
    BootDefine,
    BootManifest,
    BootOptionalManifest,
    Find { parents: bool },
    List { parents: bool },
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (Class::ClassLoader, "definePackage", ARGUMENTS) => Self::Define,
        (Class::UrlClassLoader, "definePackage", MANIFEST_ARGUMENTS) => Self::DefineManifest,
        (Class::BootClassLoader, "definePackage", ARGUMENTS) => Self::BootDefine,
        (Class::BootClassLoader, "definePackage", MANIFEST_ARGUMENTS) => Self::BootManifest,
        (Class::BootJarUrlClassLoader, "definePackageWithOptionalManifest", "(Ljava/lang/String;Ljava/util/jar/Manifest;Ljava/net/URL;)V") => Self::BootOptionalManifest,
        (Class::ClassLoader, "getPackage", BY_NAME) => Self::Find { parents: true },
        (Class::ClassLoader, "getDefinedPackage", BY_NAME) => Self::Find { parents: false },
        (Class::ClassLoader, "getDefinedPackages", ALL) => Self::List { parents: false },
        (Class::ClassLoader, "getPackages", ALL) => Self::List { parents: true },
    }

    pub(super) fn since(self) -> u16 {
        match self {
            Self::Find { parents: false } | Self::List { parents: false } => 9,
            _ => 8,
        }
    }

    pub(super) fn access(self) -> u16 {
        match self {
            Self::Define
            | Self::DefineManifest
            | Self::BootDefine
            | Self::BootManifest
            | Self::Find { parents: true }
            | Self::List { parents: true } => PROTECTED,
            Self::BootOptionalManifest => FINAL,
            _ => PUBLIC | FINAL,
        }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        match self {
            Self::Define => define(linker, code),
            Self::DefineManifest => define_manifest(linker, code, false),
            Self::BootDefine => boot_define(linker, code),
            Self::BootManifest => define_manifest(linker, code, true),
            Self::BootOptionalManifest => {
                define_url_package(1, 2, 3, 4, 5, linker, code)?;
                Ok(vec![PAYLOAD; 2])
            }
            Self::Find { parents } => find(parents, linker, code),
            Self::List { parents: false } => list(linker, code),
            Self::List { parents: true } => list_with_parents(linker, code),
        }
    }
}

pub(in crate::wasm::bytecode) fn map<R: Read + Seek>(
    linker: &mut Linker<R>,
) -> Result<(Signature, Body)> {
    const LOADER: u32 = 0;
    const CREATE: u32 = 1;
    const MAP: u32 = 2;
    let loader = linker.classes.load_builtin(Builtin::ClassLoader);
    let (map, init) = class_map_constructor(linker)?;
    // Non-bootstrap loaders already own their package maps. The bootstrap
    // loader has no Java object to carry that state across linked images.
    let bootstrap = linker.builtin_global("java/lang/ClassLoader/bootstrapPackages", Value::Ref(map));
    let core = linker.bootstrap_package();
    let mut code = vec![
        W::LocalGet(LOADER),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(CREATE),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::Call(core),
        W::Drop,
        W::End,
        W::GlobalGet(bootstrap),
        W::LocalTee(MAP),
        W::RefIsNull,
        W::LocalGet(CREATE),
        W::I32And,
        W::If(BlockType::Empty),
        W::StructNewDefault(map),
        W::LocalTee(MAP),
        W::Call(init),
        W::LocalGet(MAP),
        W::GlobalSet(bootstrap),
        W::End,
        W::LocalGet(MAP),
        W::Return,
        W::End,
        W::LocalGet(CREATE),
        W::If(BlockType::Empty),
    ];
    ensure_class_map(LOADER_PACKAGES, MAP, linker, &mut code)?;
    code.extend([W::LocalGet(MAP), W::Return, W::End]);
    field(loader, LOADER_PACKAGES, LOADER, &mut code);
    code.push(W::End);
    Ok((
        Signature {
            params: vec![Value::Ref(loader), Value::Int],
            result: Some(Value::Ref(map)),
        },
        Body::new([PAYLOAD], code),
    ))
}

pub(in crate::wasm::bytecode) fn register<R: Read + Seek>(
    linker: &mut Linker<R>,
) -> Result<(Signature, Body)> {
    let loader = linker.classes.load_builtin(Builtin::ClassLoader);
    let package = linker.builtin_instance(PACKAGE);
    let map = linker.loader_package_map();
    let put = class_map_call(
        linker,
        "putIfAbsent",
        "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
    )?;
    let mut code = vec![W::LocalGet(0), W::I32Const(1), W::Call(map)];
    field(package, package::NAME, 1, &mut code);
    code.extend([
        W::LocalGet(1),
        W::Call(put),
        W::LocalTee(2),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        W::LocalGet(1),
        W::Else,
        W::LocalGet(2),
        W::End,
        W::End,
    ]);
    Ok((
        Signature {
            params: vec![Value::Ref(loader), Value::Ref(package)],
            result: Some(Value::Ref(package)),
        },
        Body::new([PAYLOAD], code),
    ))
}

fn define<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const NAME: u32 = 1;
    const PACKAGE_OBJECT: u32 = 9;
    nonnull(NAME, linker, code);
    let failure = linker.exception(Builtin::IllegalArgumentException);
    if linker.classes.target_release() < 9 {
        let loader = linker.classes.load_builtin(Builtin::ClassLoader);
        let lookup = super::loader_method(linker, loader, "getPackage", BY_NAME)?;
        code.extend([
            W::LocalGet(0),
            W::LocalGet(NAME),
            W::Call(lookup),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
        ]);
        exceptions::throw_new_with_message(failure, W::LocalGet(NAME), code);
        code.push(W::End);
    }
    code.push(W::LocalGet(0));
    // NamedPackage interns the package name from Java 9 onwards, including
    // packages explicitly defined by a custom loader.
    let name = if linker.classes.target_release() >= 9 {
        code.push(W::LocalGet(NAME));
        W::Call(virtual_call(
            Builtin::String,
            "intern",
            "()Ljava/lang/String;",
            linker,
        )?)
    } else {
        W::LocalGet(NAME)
    };
    code.extend(package::runtime_fields(name, (2..=8).map(W::LocalGet)));
    code.extend([
        W::StructNew(linker.builtin_instance(PACKAGE)),
        W::LocalTee(PACKAGE_OBJECT),
        W::Call(linker.register_loader_package()),
        W::LocalGet(PACKAGE_OBJECT),
        W::RefEq,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    exceptions::throw_new_with_message(failure, W::LocalGet(NAME), code);
    code.push(W::End);
    if linker.classes.target_release() >= 9 {
        let string = linker.runtime_string();
        code.extend([
            W::LocalGet(0),
            W::LocalGet(NAME),
            W::RefCastNonNull(HeapType::Concrete(string)),
            W::I32Const(1),
            W::Call(linker.import(Import::RegisterLoaderPackageName)),
        ]);
    }
    code.push(W::LocalGet(PACKAGE_OBJECT));
    Ok(vec![PAYLOAD])
}

// An appended JAR uses the system loader's package table. Its loader need
// not extend URLClassLoader, so share the manifest parser directly.
pub(in crate::wasm::bytecode) fn agent_manifest<R: Read + Seek>(
    linker: &mut Linker<R>,
) -> Result<(Signature, Body)> {
    let mut code = Vec::new();
    let locals = define_manifest(linker, &mut code, false)?;
    code.push(W::End);
    Ok((
        Signature {
            params: vec![
                Value::Ref(linker.classes.load_builtin(Builtin::ClassLoader)),
                Value::Ref(linker.runtime_string()),
                Value::Ref(linker.classes.load_builtin(MANIFEST)),
                Value::Ref(linker.classes.load_builtin(Builtin::Url)),
            ],
            result: Some(Value::Ref(linker.builtin_instance(PACKAGE))),
        },
        Body::new(locals, code),
    ))
}

// An exploded Boot loader consults its root only for the attributes
// overload. The manifest overload already has a source for the attributes.
fn boot_define<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const ARCHIVE: &str = "org/springframework/boot/loader/launch/Archive";
    const TEMP: u32 = 9;
    let loader = linker.classes.load_builtin(Builtin::BootClassLoader);
    if linker.classes.launcher_file(ARCHIVE).is_some() {
        let get = linker
            .virtual_call(
                loader,
                &MethodRef {
                    class: ARCHIVE.into(),
                    name: "getManifest".into(),
                    descriptor: "()Ljava/util/jar/Manifest;".into(),
                },
                true,
            )?
            .0;
        let owner = linker.classes.name(loader).to_owned();
        let manifest = linker
            .virtual_call(
                loader,
                &MethodRef {
                    class: owner,
                    name: "definePackage".into(),
                    descriptor: MANIFEST_ARGUMENTS.into(),
                },
                false,
            )?
            .0;
        field(loader, linker.classes.field_index(loader, 0), 0, code);
        code.extend([
            W::LocalTee(TEMP),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::Block(BlockType::Empty),
        ]);
        exceptions::open_catch(code);
        code.extend([W::LocalGet(TEMP), W::Call(get), W::LocalSet(TEMP), W::Br(2)]);
        exceptions::close_catch(code);
        code.push(W::LocalTee(TEMP));
        let io = linker.exception(Builtin::IOException);
        linker.type_test(io, code);
        code.extend([
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::LocalGet(TEMP),
            W::Throw(exceptions::TAG),
            W::End,
            W::RefNull(NULL_REF),
            W::LocalSet(TEMP),
            W::End,
            W::LocalGet(TEMP),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::LocalGet(0),
            W::LocalGet(1),
            W::LocalGet(TEMP),
            W::LocalGet(8),
            W::Call(manifest),
            W::Return,
            W::End,
            W::End,
        ]);
    }
    define(linker, code)
}

fn define_manifest<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
    boot: bool,
) -> Result<Vec<ValType>> {
    const SECTION: u32 = 4;
    const MAIN: u32 = 5;
    const FIRST_ATTRIBUTE: u32 = 6;
    let keys = package::ATTRIBUTES.into_iter().chain(["Sealed"]);
    let values = FIRST_ATTRIBUTE..FIRST_ATTRIBUTE + keys.clone().count() as u32;
    let lookup = virtual_call(
        ATTRIBUTES,
        "getValue",
        "(Ljava/lang/String;)Ljava/lang/String;",
        linker,
    )?;
    nonnull(1, linker, code);
    nonnull(2, linker, code);
    section_attributes(1, 2, linker, code)?;
    code.extend([
        W::LocalTee(SECTION),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    for (slot, key) in values.clone().zip(keys.clone()) {
        code.extend([
            W::LocalGet(SECTION),
            W::Call(concat::word(key, linker)),
            W::Call(lookup),
            W::LocalSet(slot),
        ]);
    }
    code.push(W::End);

    let main = virtual_call(
        MANIFEST,
        "getMainAttributes",
        "()Ljava/util/jar/Attributes;",
        linker,
    )?;
    code.extend([
        W::LocalGet(2),
        W::Call(main),
        W::LocalTee(MAIN),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    for (slot, key) in values.clone().zip(keys) {
        code.extend([
            W::LocalGet(slot),
            W::RefIsNull,
            W::If(BlockType::Empty),
            W::LocalGet(MAIN),
            W::Call(concat::word(key, linker)),
            W::Call(lookup),
            W::LocalSet(slot),
            W::End,
        ]);
    }
    code.extend([W::End, W::LocalGet(0), W::LocalGet(1)]);
    code.extend(
        (FIRST_ATTRIBUTE..FIRST_ATTRIBUTE + package::ATTRIBUTES.len() as u32).map(W::LocalGet),
    );
    code.extend([
        W::Call(concat::word("true", linker)),
        W::LocalGet(values.end - 1),
        W::Call(virtual_call(
            Builtin::String,
            "equalsIgnoreCase",
            "(Ljava/lang/String;)Z",
            linker,
        )?),
        W::If(BlockType::Result(PAYLOAD)),
        W::LocalGet(3),
        W::Else,
        W::RefNull(NULL_REF),
        W::End,
    ]);
    // Avoid re-entering the root lookup while expanding a manifest.
    let define = if boot {
        let loader = linker.classes.load_builtin(Builtin::BootClassLoader);
        linker
            .special_call(
                loader,
                &MethodRef {
                    class: Builtin::ClassLoader.name().into(),
                    name: "definePackage".into(),
                    descriptor: ARGUMENTS.into(),
                },
                false,
            )?
            .0
    } else {
        virtual_call(Builtin::ClassLoader, "definePackage", ARGUMENTS, linker)?
    };
    code.push(W::Call(define));
    Ok(vec![PAYLOAD; 2 + values.len()])
}

fn section_attributes<R: Read + Seek>(
    name: u32,
    manifest: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let replace = virtual_call(Builtin::String, "replace", "(CC)Ljava/lang/String;", linker)?;
    let concat = virtual_call(
        Builtin::String,
        "concat",
        "(Ljava/lang/String;)Ljava/lang/String;",
        linker,
    )?;
    let lookup = virtual_call(
        MANIFEST,
        "getAttributes",
        "(Ljava/lang/String;)Ljava/util/jar/Attributes;",
        linker,
    )?;
    code.extend([
        W::LocalGet(manifest),
        W::LocalGet(name),
        W::I32Const(i32::from(b'.')),
        W::I32Const(i32::from(b'/')),
        W::Call(replace),
        W::Call(concat::word("/", linker)),
        W::Call(concat),
        W::Call(lookup),
    ]);
    Ok(())
}

// Boot's optimized loader calls this directly. URLClassLoader additionally
// looks up the package before definition and enforces sealing afterwards.
fn define_url_package<R: Read + Seek>(
    name: u32,
    manifest: u32,
    location: u32,
    existing: u32,
    scratch: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let lookup = if linker.classes.target_release() < 9 {
        "getPackage"
    } else {
        "getDefinedPackage"
    };
    let find = virtual_call(Builtin::ClassLoader, lookup, BY_NAME, linker)?;
    let loader = linker.classes.load_builtin(Builtin::UrlClassLoader);
    let define_manifest = linker
        .virtual_call(
            loader,
            &MethodRef {
                class: Builtin::UrlClassLoader.name().into(),
                name: "definePackage".into(),
                descriptor: MANIFEST_ARGUMENTS.into(),
            },
            false,
        )?
        .0;
    code.push(W::Block(BlockType::Empty));
    exceptions::open_catch(code);
    code.extend([
        W::LocalGet(manifest),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::LocalGet(name),
    ]);
    code.extend(std::iter::repeat_n(W::RefNull(NULL_REF), 7));
    code.extend([
        W::Call(virtual_call(
            Builtin::ClassLoader,
            "definePackage",
            ARGUMENTS,
            linker,
        )?),
        W::Drop,
        W::Else,
    ]);
    let args = [W::LocalGet(0), W::LocalGet(name), W::LocalGet(manifest), W::LocalGet(location)];
    let agent = linker.classes.has_launcher_agent() && linker.classes.system_loader().is_none();
    if agent {
        code.extend([
            W::LocalGet(0),
            W::Call(linker.loader(super::SYSTEM)),
            W::RefEq,
            W::If(BlockType::Result(PAYLOAD)),
        ]);
        code.extend(args.clone());
        code.extend([W::Call(linker.agent_manifest_package()), W::Else]);
    }
    code.extend(args);
    code.push(W::Call(define_manifest));
    if agent {
        code.push(W::End);
    }
    code.extend([
        W::Drop,
        W::End,
        W::Br(2),
    ]);
    exceptions::close_catch(code);
    code.push(W::LocalTee(scratch));
    let duplicate = linker.exception(Builtin::IllegalArgumentException);
    linker.type_test(duplicate, code);
    code.extend([
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(scratch),
        W::Throw(exceptions::TAG),
        W::End,
        W::LocalGet(0),
        W::LocalGet(name),
        W::Call(find),
        W::LocalTee(existing),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::Call(concat::word("Cannot find package ", linker)),
        W::LocalGet(name),
        W::Call(linker.concatenate_strings(2)),
        W::LocalSet(scratch),
    ]);
    let error = linker.exception(Builtin::AssertionError);
    exceptions::throw_new_with_message(error, W::LocalGet(scratch), code);
    code.extend([W::End, W::End]);
    Ok(())
}

pub(super) fn prepare_url_package<R: Read + Seek>(
    name: u32,
    manifest: u32,
    location: u32,
    existing: u32,
    scratch: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let lookup = if linker.classes.target_release() < 9 {
        "getPackage"
    } else {
        "getDefinedPackage"
    };
    let find = virtual_call(Builtin::ClassLoader, lookup, BY_NAME, linker)?;
    code.extend([
        W::LocalGet(0),
        W::LocalGet(name),
        W::Call(find),
        W::LocalTee(existing),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    define_url_package(name, manifest, location, existing, scratch, linker, code)?;
    code.push(W::End);

    // On successful definition the new package was just created with these manifest attributes.
    code.extend([
        W::LocalGet(existing),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(existing),
        W::Call(virtual_call(PACKAGE, "isSealed", "()Z", linker)?),
        W::If(BlockType::Empty),
        W::LocalGet(existing),
        W::LocalGet(location),
        W::Call(virtual_call(
            PACKAGE,
            "isSealed",
            "(Ljava/net/URL;)Z",
            linker,
        )?),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    seal_error(
        "sealing violation: package ",
        name,
        " is sealed",
        scratch,
        linker,
        code,
    );
    code.extend([
        W::End,
        W::Else,
        W::LocalGet(manifest),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    manifest_sealed(name, manifest, scratch, linker, code)?;
    code.push(W::If(BlockType::Empty));
    if linker.classes.has_launcher_agent() && linker.classes.system_loader().is_none() {
        code.extend([
            W::LocalGet(0),
            W::Call(linker.loader(super::SYSTEM)),
            W::RefEq,
            W::If(BlockType::Empty),
        ]);
        seal_error(
            "sealing violation: can't seal package ",
            name,
            ": already defined",
            scratch,
            linker,
            code,
        );
        code.push(W::End);
    }
    seal_error(
        "sealing violation: can't seal package ",
        name,
        ": already loaded",
        scratch,
        linker,
        code,
    );
    code.extend([W::End, W::End, W::End, W::End]);
    Ok(())
}

fn manifest_sealed<R: Read + Seek>(
    name: u32,
    manifest: u32,
    scratch: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let value = virtual_call(
        ATTRIBUTES,
        "getValue",
        "(Ljava/lang/String;)Ljava/lang/String;",
        linker,
    )?;
    let sealed = concat::word("Sealed", linker);
    let main = virtual_call(
        MANIFEST,
        "getMainAttributes",
        "()Ljava/util/jar/Attributes;",
        linker,
    )?;
    code.push(W::Block(BlockType::Empty));
    section_attributes(name, manifest, linker, code)?;
    code.extend([
        W::LocalTee(scratch),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(scratch),
        W::Call(sealed),
        W::Call(value),
        W::LocalTee(scratch),
        W::RefIsNull,
        W::I32Eqz,
        W::BrIf(1),
        W::End,
        W::LocalGet(manifest),
        W::Call(main),
        W::LocalTee(scratch),
        W::RefIsNull,
        W::BrIf(0),
        W::LocalGet(scratch),
        W::Call(sealed),
        W::Call(value),
        W::LocalSet(scratch),
        W::End,
        W::Call(concat::word("true", linker)),
        W::LocalGet(scratch),
        W::Call(virtual_call(
            Builtin::String,
            "equalsIgnoreCase",
            "(Ljava/lang/String;)Z",
            linker,
        )?),
    ]);
    Ok(())
}

fn seal_error<R: Read + Seek>(
    prefix: &str,
    name: u32,
    suffix: &str,
    scratch: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.extend([
        W::Call(concat::word(prefix, linker)),
        W::LocalGet(name),
        W::Call(concat::word(suffix, linker)),
        W::Call(linker.concatenate_strings(3)),
        W::LocalSet(scratch),
    ]);
    let error = linker.exception(Builtin::SecurityException);
    exceptions::throw_new_with_message(error, W::LocalGet(scratch), code);
}

/// Translate package arguments only when the deployment has an unambiguous
/// Jakarta package. Keep real javax packages and Java SE packages distinct.
pub(in crate::wasm::bytecode) fn remap_package<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    use crate::wasm::bytecode::{classes::package, declarations, platform};
    use std::collections::BTreeSet;
    if !linker.classes.servlet_namespace_remapped() {
        return;
    }
    let release = linker.classes.target_release();
    let names = linker.classes.classpath_class_names();
    let packages = names
        .iter()
        .map(String::as_str)
        .chain(declarations::platform_resource_names(release).map(|(_, name)| name))
        .filter(|name| name.starts_with("jakarta/") || name.starts_with("javax/"))
        .map(package)
        .collect::<BTreeSet<_>>();
    code.push(W::Block(BlockType::Empty));
    for name in &packages {
        let Some(suffix) = name.strip_prefix("jakarta/") else {
            continue;
        };
        let legacy = format!("javax/{suffix}");
        if packages.contains(legacy.as_str())
            || platform::module_of(release.max(11), &legacy).is_some()
        {
            continue;
        }
        code.extend([
            W::LocalGet(1),
            W::Call(concat::word(&legacy.replace('/', "."), linker)),
            W::Call(linker.string_equals()),
            W::If(BlockType::Empty),
            W::Call(concat::word(&name.replace('/', "."), linker)),
            W::LocalSet(1),
            W::Br(1),
            W::End,
        ]);
    }
    code.push(W::End);
}

fn find<R: Read + Seek>(
    parents: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    if linker.classes.target_release() >= 9 {
        code.extend([W::LocalGet(1), W::RefIsNull, W::If(BlockType::Empty)]);
        let message = concat::word("name cannot be null", linker);
        exceptions::throw_new_with_message(
            linker.exception(Builtin::NullPointerException),
            W::Call(message),
            code,
        );
        code.push(W::End);
    } else {
        nonnull(1, linker, code);
    }
    remap_package(linker, code);
    let loader = linker.classes.load_builtin(Builtin::ClassLoader);
    let map = linker.loader_package_map();
    let get = class_map_call(linker, "get", "(Ljava/lang/Object;)Ljava/lang/Object;")?;
    code.push(W::Loop(BlockType::Empty));
    code.extend([
        W::LocalGet(0),
        W::I32Const(0),
        W::Call(map),
        W::LocalTee(2),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(2),
        W::LocalGet(1),
        W::Call(get),
        W::LocalTee(2),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(2),
        W::Return,
        W::End,
        W::End,
    ]);
    if parents {
        code.extend([
            W::LocalGet(0),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
        ]);
        field(loader, LOADER_PARENT, 0, code);
        code.push(W::LocalSet(0));
        if linker.classes.target_release() < 9 {
            let inherited = super::loader_method(linker, loader, "getPackage", BY_NAME)?;
            code.extend([
                W::LocalGet(0),
                W::RefIsNull,
                W::I32Eqz,
                W::If(BlockType::Empty),
                W::LocalGet(0),
                W::LocalGet(1),
                W::Call(inherited),
                W::Return,
                W::End,
            ]);
        }
        code.extend([W::Br(1), W::End]);
    }
    code.extend([W::End, W::RefNull(NULL_REF)]);
    Ok(vec![PAYLOAD])
}

fn list<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let array = linker.classes.load("[Ljava/lang/Package;")?;
    let map = linker.loader_package_map();
    let values = class_map_call(linker, "values", "()Ljava/util/Collection;")?;
    let to_array = virtual_call(
        Builtin::Collections(collections::Class::Collection),
        "toArray",
        "([Ljava/lang/Object;)[Ljava/lang/Object;",
        linker,
    )?;
    code.extend([
        W::LocalGet(0),
        W::I32Const(0),
        W::Call(map),
        W::LocalTee(1),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        W::I32Const(0),
        W::ArrayNewDefault(array),
        W::Else,
        W::LocalGet(1),
        W::Call(values),
        W::I32Const(0),
        W::ArrayNewDefault(array),
        W::Call(to_array),
        W::End,
    ]);
    Ok(vec![PAYLOAD])
}

fn list_with_parents<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const LIST: u32 = 1;
    const MAP: u32 = 2;
    let legacy = linker.classes.target_release() < 9;
    let loader = linker.classes.load_builtin(Builtin::ClassLoader);
    let array = linker.classes.load("[Ljava/lang/Package;")?;
    let map = linker.loader_package_map();
    let values = class_map_call(linker, "values", "()Ljava/util/Collection;")?;
    let list = Builtin::Collections(collections::Class::ArrayList);
    new_collection(list, LIST, linker, code)?;
    if legacy {
        new_collection(
            Builtin::Collections(collections::Class::HashSet),
            3,
            linker,
            code,
        )?;
    }
    code.extend([
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(0),
        W::I32Const(0),
        W::Call(map),
        W::LocalTee(MAP),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    if legacy {
        collect_distinct_packages(values, linker, code)?;
    } else {
        let add_all = virtual_call(list, "addAll", "(Ljava/util/Collection;)Z", linker)?;
        code.extend([
            W::LocalGet(LIST),
            W::LocalGet(MAP),
            W::Call(values),
            W::Call(add_all),
            W::Drop,
        ]);
    }
    code.extend([W::End, W::LocalGet(0), W::RefIsNull, W::BrIf(1)]);
    field(loader, LOADER_PARENT, 0, code);
    let to_array = virtual_call(
        list,
        "toArray",
        "([Ljava/lang/Object;)[Ljava/lang/Object;",
        linker,
    )?;
    code.extend([
        W::LocalSet(0),
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(LIST),
        W::I32Const(0),
        W::ArrayNewDefault(array),
        W::Call(to_array),
    ]);
    Ok(vec![PAYLOAD; if legacy { 5 } else { 2 }])
}

fn collect_distinct_packages<R: Read + Seek>(
    values: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    const LIST: u32 = 1;
    const MAP: u32 = 2;
    const SEEN: u32 = 3;
    const ITERATOR: u32 = 4;
    const ENTRY: u32 = 5;
    let package = linker.classes.load_builtin(PACKAGE);
    let iterator = Builtin::Collections(collections::Class::Iterator);
    let iter = virtual_call(
        Builtin::Collections(collections::Class::Collection),
        "iterator",
        "()Ljava/util/Iterator;",
        linker,
    )?;
    let has_next = virtual_call(iterator, "hasNext", "()Z", linker)?;
    let next = virtual_call(iterator, "next", "()Ljava/lang/Object;", linker)?;
    let accept = virtual_call(
        Builtin::Collections(collections::Class::HashSet),
        "add",
        "(Ljava/lang/Object;)Z",
        linker,
    )?;
    let add = virtual_call(
        Builtin::Collections(collections::Class::ArrayList),
        "add",
        "(Ljava/lang/Object;)Z",
        linker,
    )?;
    code.extend([
        W::LocalGet(MAP),
        W::Call(values),
        W::Call(iter),
        W::LocalSet(ITERATOR),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(ITERATOR),
        W::Call(has_next),
        W::I32Eqz,
        W::BrIf(1),
        W::LocalGet(ITERATOR),
        W::Call(next),
        W::LocalSet(ENTRY),
        W::LocalGet(SEEN),
    ]);
    field(package, package::NAME, ENTRY, code);
    code.extend([
        W::Call(accept),
        W::If(BlockType::Empty),
        W::LocalGet(LIST),
        W::LocalGet(ENTRY),
        W::Call(add),
        W::Drop,
        W::End,
        W::Br(0),
        W::End,
        W::End,
    ]);
    Ok(())
}

fn new_collection<R: Read + Seek>(
    builtin: Builtin,
    local: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let ty = linker.builtin_instance(builtin);
    let init = linker
        .construct(
            super::super::classes::OBJECT,
            &MethodRef {
                class: builtin.name().into(),
                name: "<init>".into(),
                descriptor: "()V".into(),
            },
            ty,
            ty,
        )?
        .expect("collection constructor");
    code.extend([W::StructNewDefault(ty), W::LocalTee(local), W::Call(init)]);
    Ok(())
}

pub(in crate::wasm::bytecode) fn of_defined_class<R: Read + Seek>(
    linker: &mut Linker<R>,
) -> Result<(Signature, Body)> {
    const NAME: u32 = 1;
    const EXISTING: u32 = 2;
    let mirror = linker.classes.load_builtin(Builtin::Class);
    let package = linker.builtin_instance(PACKAGE);
    let mut code = Vec::new();
    let legacy = linker.classes.target_release() < 9;
    if linker.classes.shared_builtin_state() && !legacy {
        field(
            mirror,
            crate::wasm::dynamic_class::MIRROR_KIND,
            0,
            &mut code,
        );
        code.extend([
            W::I32Const(crate::wasm::dynamic_class::PROXY_CLASS_KIND),
            W::I32And,
            W::If(BlockType::Empty),
        ]);
        field(mirror, lookup::DEFINING_LOADER, 0, &mut code);
        code.extend([
            W::RefIsNull,
            W::If(BlockType::Empty),
            W::RefNull(NULL_REF),
            W::Return,
            W::End,
        ]);
        let string = linker.runtime_string();
        let module = linker.builtin_instance(Builtin::Language(language::Class::Module));
        field(mirror, lookup::DEFINING_LOADER, 0, &mut code);
        field(mirror, lookup::PACKAGE_NAME, 0, &mut code);
        code.push(W::RefCastNonNull(HeapType::Concrete(string)));
        field(mirror, lookup::MODULE, 0, &mut code);
        code.extend([
            W::RefCastNonNull(HeapType::Concrete(module)),
            W::StructGet {
                struct_type_index: module,
                field_index: language::module::ID,
            },
            W::I32Eqz,
            W::Call(linker.import(Import::RegisterLoaderPackageName)),
            W::End,
        ]);
    }
    field(mirror, lookup::PACKAGE_NAME, 0, &mut code);
    code.push(W::LocalSet(NAME));
    if legacy {
        code.extend([
            W::LocalGet(NAME),
            W::Call(virtual_call(Builtin::String, "isEmpty", "()Z", linker)?),
            W::If(BlockType::Empty),
            W::RefNull(NULL_REF),
            W::Return,
            W::End,
        ]);
    }
    field(mirror, lookup::DEFINING_LOADER, 0, &mut code);
    code.push(W::LocalGet(NAME));
    if legacy {
        let owner = linker.classes.load_builtin(Builtin::ClassLoader);
        let lookup = super::loader_method(linker, owner, "getPackage", BY_NAME)?;
        code.push(W::Call(lookup));
    } else {
        let owner = linker.classes.load_builtin(Builtin::ClassLoader);
        let lookup = super::loader_method(linker, owner, "getDefinedPackage", BY_NAME)?;
        code.extend([
            W::Call(lookup),
            W::LocalTee(EXISTING),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::LocalGet(EXISTING),
            W::Return,
            W::End,
        ]);
        field(mirror, lookup::DEFINING_LOADER, 0, &mut code);
        code.extend(package::runtime_fields(
            W::LocalGet(NAME),
            std::iter::repeat_n(W::RefNull(NULL_REF), 7),
        ));
        code.extend([
            W::StructNew(package),
            W::Call(linker.register_loader_package()),
        ]);
    }
    code.push(W::End);
    Ok((
        Signature {
            params: vec![Value::Ref(mirror)],
            result: Some(Value::Ref(package)),
        },
        Body::new([PAYLOAD, PAYLOAD], code),
    ))
}
