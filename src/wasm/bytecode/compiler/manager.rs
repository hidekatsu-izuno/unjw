//! Standard file manager over the guest's WASI paths.

mod input;
mod modules;
mod options;

use wasm_encoder::{HeapType, RefType};

use crate::java::classfile::VARARGS;

use super::{
    super::{collections, documents::nonnull, filesystem::path, streams},
    task::{Iteration, ListBuilder},
    *,
};
pub(super) use input::{ARCHIVE_FIELDS, ARCHIVE_MEMBER};
pub(super) use modules::{MODULE_FIELDS, Method as ModuleMethod};

pub(super) const GET_STANDARD_MANAGER: &str = "(Ljavax/tools/DiagnosticListener;Ljava/util/Locale;Ljava/nio/charset/Charset;)Ljavax/tools/StandardJavaFileManager;";
pub(super) const FILE_OBJECTS: &str = "(Ljava/lang/Iterable;)Ljava/lang/Iterable;";
pub(super) const SET_FILE_LOCATION: &str =
    "(Ljavax/tools/JavaFileManager$Location;Ljava/lang/Iterable;)V";
pub(super) const SET_PATH_LOCATION: &str =
    "(Ljavax/tools/JavaFileManager$Location;Ljava/util/Collection;)V";
pub(super) const LOCATION: &str = "(Ljavax/tools/JavaFileManager$Location;)Ljava/lang/Iterable;";
const PATH_RESULT: &str = "()Ljava/nio/file/Path;";
const FILE_RESULT: &str = "()Ljava/io/File;";
pub(super) const CHARSET: u32 = 0;
const LOCATIONS: u32 = 1;
const JAR_RELEASE: u32 = 2;
const ARCHIVES: u32 = 3;
pub(super) const MODULES: u32 = 4;
const FACTORY: u32 = 5;
const LOCATIONS_INITIALIZED: u32 = 6;
pub(super) const MANAGER_FIELDS: &[ValType] = &[
    PAYLOAD,
    PAYLOAD,
    ValType::I32,
    ValType::Ref(RefType::EXTERNREF),
    ValType::Ref(RefType::EXTERNREF),
    PAYLOAD,
    ValType::I32,
];
const FILE_PATH: u32 = 2;
const FILE_CHARSET: u32 = 3;
const USER_PATH: u32 = 4;
const MANAGER: Builtin = Builtin::Compiler(JavacFileManager);
pub(super) const PATH_FILE: Builtin = Builtin::Compiler(PathFileObject);
const PATH: Builtin = Builtin::NioPath(path::Class::Path);
const PATHS: Builtin = Builtin::NioPath(path::Class::Paths);
const KIND: Builtin = Builtin::Compiler(JavaFileKind);
const MAP: Builtin = Builtin::Collections(collections::Class::HashMap);
const LIST: Builtin = Builtin::Collections(collections::Class::ArrayList);

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Input {
    String,
    File,
    Path,
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    GetPath,
    SetFactory,
    Create,
    Files(Input, bool, u16),
    AsPath,
    SetLocation(bool),
    Location(bool),
    HasLocation,
    Option(bool),
    ClassLoader,
    ServiceLoader,
    SameFile,
    Cleanup(bool),
    ForOutput(bool),
    List,
    Find(bool),
    InferName,
    FileName,
    FileEquals,
    FileHash,
    ArchiveName,
    ArchiveCompatible,
    ArchiveEquals,
    ArchiveHash,
    FileModified,
    FileDelete,
    Contents,
    OpenInput,
    OpenOutput,
    Module(ModuleMethod),
}

impl Method {
    pub fn access(self, class: Class) -> u16 {
        if matches!(self, Self::GetPath) {
            return PUBLIC | ABSTRACT | VARARGS;
        }
        let mut flags = PUBLIC;
        if matches!(class, DocumentationTool | JavaCompiler | StandardJavaFileManager)
            && !matches!(self, Self::Module(_) | Self::SetFactory)
        {
            flags |= ABSTRACT;
        }
        if matches!(self, Self::Files(_, true, _)) {
            flags |= VARARGS;
        }
        flags
    }

    pub fn since(self) -> u16 {
        match self {
            Self::Files(_, _, since) => since,
            Self::ServiceLoader | Self::GetPath | Self::SetFactory | Self::AsPath | Self::SetLocation(true) | Self::Location(true) | Self::Module(_) => 9,
            _ => 8,
        }
    }

    pub fn emit<R: Read + Seek>(
        self,
        class: Class,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        if self.access(class) & ABSTRACT != 0 {
            code.push(W::Unreachable);
            return Ok(vec![]);
        }
        match self {
            Self::GetPath => unreachable!("abstract path factory method"),
            Self::SetFactory => {
                if class == JavacFileManager {
                    nonnull(1, linker, code);
                    let ty = linker.builtin_instance(MANAGER);
                    code.extend([W::LocalGet(0), W::RefCastNonNull(HeapType::Concrete(ty)), W::LocalGet(1),
                        W::StructSet { struct_type_index: ty, field_index: FACTORY }]);
                }
                Ok(vec![])
            }
            Self::Create => create(linker, code),
            Self::Files(input, array, _) => files(input, array, linker, code),
            Self::AsPath => {
                let file = require_path_file(1, linker, code);
                field(file, FILE_PATH, 1, code);
                Ok(vec![])
            }
            Self::SetLocation(paths) => set_location(paths, linker, code),
            Self::Location(paths) => get_location(paths, linker, code),
            Self::ClassLoader => class_loader(linker, code),
            Self::ServiceLoader => service_loader(linker, code),
            Self::Option(handle) => options::emit(handle, linker, code),
            Self::HasLocation => {
                nonnull(1, linker, code);
                if linker.classes.target_release() >= 11 {
                    let standard = Builtin::Compiler(StandardLocation);
                    let class = linker.classes.load_builtin(standard);
                    modules::system_name(1, linker, code);
                    code.extend([
                        W::RefIsNull,
                        W::I32Eqz,
                        W::Call(linker.initialize(class)),
                        W::LocalGet(1),
                        W::GlobalGet(linker.object_constant(standard, "SYSTEM_MODULES").index),
                        W::RefEq,
                        W::I32Or,
                        W::If(BlockType::Empty),
                        W::I32Const(1),
                        W::Return,
                        W::End,
                    ]);
                }
                get_paths(0, W::LocalGet(1), linker, code)?;
                code.extend([W::RefIsNull, W::I32Eqz]);
                Ok(vec![])
            }
            Self::SameFile => same_file(linker, code),
            Self::Cleanup(close) => {
                if close {
                    let manager = linker.classes.load_builtin(MANAGER);
                    code.extend([
                        W::LocalGet(0),
                        W::RefCastNonNull(HeapType::Concrete(manager)),
                        W::Call(linker.import(Import::NewJavaCompilerArchiveCache)),
                        W::StructSet {
                            struct_type_index: manager,
                            field_index: ARCHIVES,
                        },
                        W::LocalGet(0),
                        W::RefCastNonNull(HeapType::Concrete(manager)),
                        W::Call(linker.import(Import::NewJavaCompilerModuleTable)),
                        W::StructSet {
                            struct_type_index: manager,
                            field_index: MODULES,
                        },
                    ]);
                }
                Ok(vec![])
            }
            Self::ForOutput(resource) => for_output(resource, linker, code),
            Self::List => input::lookup(input::Lookup::List, linker, code),
            Self::Find(resource) => input::lookup(input::Lookup::Find(resource), linker, code),
            Self::InferName => input::infer_name(linker, code),
            Self::ArchiveName => input::archive_name(linker, code),
            Self::ArchiveCompatible => input::archive_compatible(linker, code),
            Self::ArchiveEquals => input::archive_equals(linker, code),
            Self::ArchiveHash => input::archive_hash(linker, code),
            Self::FileEquals => {
                let file = linker.classes.load_builtin(PATH_FILE);
                code.extend([
                    W::LocalGet(1),
                    W::RefTestNonNull(HeapType::Concrete(file)),
                    W::If(BlockType::Result(ValType::I32)),
                ]);
                field(file, FILE_PATH, 0, code);
                field(file, FILE_PATH, 1, code);
                code.extend([
                    W::Call(virtual_call(Builtin::Object, "equals", "(Ljava/lang/Object;)Z", linker)?),
                    W::Else,
                    W::I32Const(0),
                    W::End,
                ]);
                Ok(vec![])
            }
            Self::FileHash => {
                let file = linker.classes.load_builtin(PATH_FILE);
                field(file, FILE_PATH, 0, code);
                code.push(W::Call(virtual_call(Builtin::Object, "hashCode", "()I", linker)?));
                Ok(vec![])
            }
            Self::FileName => {
                let file = linker.classes.load_builtin(PATH_FILE);
                field(file, USER_PATH, 0, code);
                code.push(W::Call(virtual_call(PATH, "toString", STR, linker)?));
                Ok(vec![])
            }
            Self::FileModified | Self::FileDelete => {
                let file = linker.classes.load_builtin(PATH_FILE);
                field(file, FILE_PATH, 0, code);
                code.push(W::Call(virtual_call(PATH, "toFile", FILE_RESULT, linker)?));
                let (name, descriptor) = if matches!(self, Self::FileModified) {
                    ("lastModified", "()J")
                } else {
                    ("delete", "()Z")
                };
                code.push(W::Call(virtual_call(
                    Builtin::File,
                    name,
                    descriptor,
                    linker,
                )?));
                Ok(vec![])
            }
            Self::Contents => read_file(true, class == ArchiveFileObject, linker, code),
            Self::OpenInput => read_file(false, class == ArchiveFileObject, linker, code),
            Self::OpenOutput => open_output(linker, code),
            Self::Module(method) => method.emit(class, linker, code),
        }
    }
}

fn create<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let manager = linker.builtin_instance(MANAGER);
    let map = linker.builtin_instance(MAP);
    let init = file_objects::constructor(MAP, "()V", OBJECT, linker)?;
    code.extend([
        W::LocalGet(3),
        W::StructNewDefault(map),
        W::LocalTee(4),
        W::Call(init),
        W::LocalGet(4),
        W::I32Const(8),
        W::Call(linker.import(Import::NewJavaCompilerArchiveCache)),
        W::Call(linker.import(Import::NewJavaCompilerModuleTable)),
        W::RefNull(NULL_REF),
        W::I32Const(0),
        W::StructNew(manager),
    ]);
    Ok(vec![PAYLOAD])
}

pub(super) fn select_task_release<R: Read + Seek>(
    manager: u32,
    options: u32,
    array: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let class = linker.classes.load_builtin(MANAGER);
    code.extend([
        W::LocalGet(manager),
        W::RefTestNonNull(HeapType::Concrete(class)),
        W::If(BlockType::Empty),
        W::LocalGet(manager),
        W::RefCastNonNull(HeapType::Concrete(class)),
        W::LocalGet(options),
        W::RefCastNonNull(HeapType::Concrete(array)),
        W::I32Const(i32::from(linker.classes.target_release())),
        W::Call(linker.import(Import::JavaCompilationTaskTarget)),
        W::StructSet {
            struct_type_index: class,
            field_index: JAR_RELEASE,
        },
        W::End,
    ]);
}

// Only strings supplied by the caller go through the custom factory.
// Stored paths have already been translated.
fn factory_path<R: Read + Seek>(
    item: u32,
    factory: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    if linker.classes.target_release() < 9 {
        code.push(W::LocalGet(item));
        return path_from_string(linker, code);
    }
    let ty = linker.builtin_instance(MANAGER);
    field(ty, FACTORY, 0, code);
    code.extend([
        W::LocalTee(factory),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        W::LocalGet(item),
    ]);
    path_from_string(linker, code)?;
    code.extend([
        W::Else,
        W::LocalGet(factory),
        W::LocalGet(item),
        W::I32Const(0),
        W::ArrayNewDefault(linker.classes.load("[Ljava/lang/String;")?),
        W::Call(virtual_call(
            Builtin::Compiler(PathFactory),
            "getPath",
            "(Ljava/lang/String;[Ljava/lang/String;)Ljava/nio/file/Path;",
            linker,
        )?),
        W::End,
    ]);
    Ok(())
}

pub(super) fn path_from_string<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let factory = static_call(
        PATHS,
        "get",
        "(Ljava/lang/String;[Ljava/lang/String;)Ljava/nio/file/Path;",
        linker,
    )?;
    let array = linker.classes.load("[Ljava/lang/String;")?;
    code.extend([W::I32Const(0), W::ArrayNewDefault(array), W::Call(factory)]);
    Ok(())
}

fn file_from_string<R: Read + Seek>(
    string: u32,
    object: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let file = linker.builtin_instance(Builtin::File);
    let init = file_objects::constructor(Builtin::File, "(Ljava/lang/String;)V", OBJECT, linker)?;
    code.extend([
        W::StructNewDefault(file),
        W::LocalTee(object),
        W::LocalGet(string),
        W::Call(init),
        W::LocalGet(object),
    ]);
    Ok(())
}

fn files<R: Read + Seek>(
    input: Input,
    array: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const INPUT: u32 = 2;
    const RESULT: u32 = 3;
    const ITERATOR: u32 = 4;
    const ITEM: u32 = 5;
    const PATH_LOCAL: u32 = 6;
    const NAME: u32 = 7;
    const FILE_KIND: u32 = 8;
    nonnull(1, linker, code);
    code.push(W::LocalGet(1));
    if array {
        code.push(W::Call(static_call(
            Builtin::Streams(streams::Class::Arrays),
            "asList",
            "([Ljava/lang/Object;)Ljava/util/List;",
            linker,
        )?));
    }
    code.push(W::LocalSet(INPUT));
    let list = ListBuilder::new(linker)?;
    let iteration = Iteration::new(linker)?;
    list.allocate(RESULT, code);
    iteration.begin(INPUT, ITERATOR, code);
    code.push(W::LocalSet(ITEM));
    nonnull(ITEM, linker, code);
    let class = match input {
        Input::String => linker.runtime_string(),
        Input::File => linker.classes.load_builtin(Builtin::File),
        Input::Path => linker.classes.load_builtin(PATH),
    };
    code.push(W::LocalGet(ITEM));
    linker.checked_cast(class, ITEM, code);
    match input {
        Input::String => {
            code.push(W::LocalSet(ITEM));
            factory_path(ITEM, PATH_LOCAL, linker, code)?;
        }
        Input::File => code.push(W::Call(virtual_call(
            Builtin::File,
            "toPath",
            PATH_RESULT,
            linker,
        )?)),
        Input::Path => {}
    }
    code.extend([
        W::LocalTee(PATH_LOCAL),
        W::Call(virtual_call(PATH, "toFile", FILE_RESULT, linker)?),
        W::Call(virtual_call(Builtin::File, "isDirectory", "()Z", linker)?),
        W::If(BlockType::Empty),
    ]);
    let message = concat::word("source file path is a directory", linker);
    exceptions::throw_new_with_message(
        linker.exception(Builtin::IllegalArgumentException),
        W::Call(message),
        code,
    );
    code.extend([
        W::End,
        W::LocalGet(PATH_LOCAL),
        W::Call(virtual_call(PATH, "toString", STR, linker)?),
        W::LocalSet(NAME),
    ]);
    file_kind(NAME, linker, code)?;
    code.push(W::LocalSet(FILE_KIND));
    path_file(PATH_LOCAL, FILE_KIND, linker, code)?;
    code.push(W::LocalSet(ITEM));
    list.append(RESULT, ITEM, code);
    iteration.finish(code);
    code.push(W::LocalGet(RESULT));
    Ok(vec![PAYLOAD; 7])
}

fn file_kind<R: Read + Seek>(
    name: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let kind_class = linker.classes.load_builtin(KIND);
    let suffix = virtual_call(Builtin::String, "endsWith", "(Ljava/lang/String;)Z", linker)?;
    code.extend([
        W::Call(linker.initialize(kind_class)),
        W::Block(BlockType::Result(PAYLOAD)),
    ]);
    for (kind, extension) in [("SOURCE", ".java"), ("CLASS", ".class"), ("HTML", ".html")] {
        code.extend([
            W::LocalGet(name),
            W::Call(concat::word(extension, linker)),
            W::Call(suffix),
            W::If(BlockType::Empty),
            W::GlobalGet(linker.object_constant(KIND, kind).index),
            W::Br(1),
            W::End,
        ]);
    }
    code.extend([
        W::GlobalGet(linker.object_constant(KIND, "OTHER").index),
        W::End,
    ]);
    Ok(())
}

fn path_file<R: Read + Seek>(
    path: u32,
    kind: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    managed_path_file(0, path, W::LocalGet(kind), linker, code)
}

pub(super) fn managed_path_file<R: Read + Seek>(
    owner: u32,
    path: u32,
    kind: W<'static>,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let file = linker.builtin_instance(PATH_FILE);
    let manager = linker.classes.load_builtin(MANAGER);
    code.extend([
        W::LocalGet(path),
        W::Call(virtual_call(PATH, "toUri", "()Ljava/net/URI;", linker)?),
        kind,
    ]);
    // Resolve once, so an alias changing later cannot invalidate a hash key.
    // Keep the spelling supplied by the caller separately for getName().
    if linker.classes.target_release() >= 11 {
        let io = linker.classes.load_builtin(Builtin::IOException);
        code.extend([
            W::Block(BlockType::Result(PAYLOAD)),
            W::Block(BlockType::Result(PAYLOAD)),
        ]);
        exceptions::open_catch(code);
        code.extend([
            W::LocalGet(path),
            W::I32Const(0),
            W::ArrayNewDefault(linker.classes.load("[Ljava/nio/file/LinkOption;")?),
            W::Call(virtual_call(PATH, "toRealPath", "([Ljava/nio/file/LinkOption;)Ljava/nio/file/Path;", linker)?),
            W::Br(3),
        ]);
        exceptions::close_catch(code);
        code.extend([
            W::BrOnCast {
                relative_depth: 0,
                from_ref_type: RefType::EQREF,
                to_ref_type: RefType { nullable: false, heap_type: HeapType::Concrete(io) },
            },
            W::Throw(exceptions::TAG),
            W::End,
            W::Drop,
            W::LocalGet(path),
            W::Call(virtual_call(PATH, "toAbsolutePath", PATH_RESULT, linker)?),
            W::Call(virtual_call(PATH, "normalize", PATH_RESULT, linker)?),
            W::End,
        ]);
    } else {
        code.push(W::LocalGet(path));
    }
    field(manager, CHARSET, owner, code);
    code.extend([W::LocalGet(path), W::StructNew(file)]);
    Ok(())
}

fn require_path_file<R: Read + Seek>(
    local: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> u32 {
    nonnull(local, linker, code);
    let file = linker.classes.load_builtin(PATH_FILE);
    code.extend([
        W::LocalGet(local),
        W::RefTestNonNull(HeapType::Concrete(file)),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    code.extend(exceptions::throw_new(
        linker.exception(Builtin::IllegalArgumentException),
    ));
    code.push(W::End);
    file
}

pub(super) fn path_basename<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let file = linker.classes.load_builtin(PATH_FILE);
    field(file, USER_PATH, 0, code);
    code.extend([
        W::Call(virtual_call(PATH, "getFileName", PATH_RESULT, linker)?),
        W::Call(virtual_call(PATH, "toString", STR, linker)?),
    ]);
    Ok(())
}

fn same_file<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let file = linker.classes.load_builtin(PATH_FILE);
    let equals = virtual_call(Builtin::Object, "equals", "(Ljava/lang/Object;)Z", linker)?;
    let canonical = linker.classes.target_release() >= 11;
    nonnull(1, linker, code);
    nonnull(2, linker, code);
    if !canonical {
        let archive = linker
            .classes
            .load_builtin(Builtin::Compiler(ArchiveFileObject));
        for local in [1, 2] {
            code.extend([
                W::LocalGet(local),
                W::RefTestNonNull(HeapType::Concrete(file)),
                W::LocalGet(local),
                W::RefTestNonNull(HeapType::Concrete(archive)),
                W::I32Or,
                W::I32Eqz,
                W::If(BlockType::Empty),
            ]);
            code.extend(exceptions::throw_new(
                linker.exception(Builtin::IllegalArgumentException),
            ));
            code.push(W::End);
        }
    }
    code.extend([W::LocalGet(1), W::LocalGet(2), W::Call(equals)]);
    Ok(vec![])
}

// JDK 8 takes a snapshot of location options on first access. Direct
// setLocation calls can still change a location after initialization.
fn initialize_locations<R: Read + Seek>(
    manager: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    if linker.classes.target_release() == 8 {
        let class = linker.classes.load_builtin(MANAGER);
        code.extend([
            W::LocalGet(manager),
            W::RefCastNonNull(HeapType::Concrete(class)),
            W::I32Const(1),
            W::StructSet {
                struct_type_index: class,
                field_index: LOCATIONS_INITIALIZED,
            },
        ]);
    }
}

pub(super) fn get_paths<R: Read + Seek>(
    manager: u32,
    location: W<'static>,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    initialize_locations(manager, linker, code);
    let class = linker.classes.load_builtin(MANAGER);
    if linker.classes.target_release() >= 11 {
        let module = linker
            .classes
            .load_builtin(Builtin::Compiler(ModuleFileLocation));
        let paths = W::StructGet {
            struct_type_index: module,
            field_index: modules::PATHS_FIELD,
        };
        code.extend([
            location.clone(),
            W::RefTestNonNull(HeapType::Concrete(module)),
            W::If(BlockType::Result(PAYLOAD)),
            location.clone(),
            W::RefCastNonNull(HeapType::Concrete(module)),
            paths.clone(),
            W::RefIsNull,
            W::If(BlockType::Result(PAYLOAD)),
            W::RefNull(NULL_REF),
            W::Else,
            location.clone(),
            W::RefCastNonNull(HeapType::Concrete(module)),
            paths,
            W::Call(static_call(
                Builtin::Streams(streams::Class::Arrays),
                "asList",
                "([Ljava/lang/Object;)Ljava/util/List;",
                linker,
            )?),
            W::End,
            W::Else,
        ]);
    }
    field(class, LOCATIONS, manager, code);
    code.extend([
        location,
        W::Call(virtual_call(
            MAP,
            "get",
            "(Ljava/lang/Object;)Ljava/lang/Object;",
            linker,
        )?),
    ]);
    if linker.classes.target_release() >= 11 {
        code.push(W::End);
    }
    Ok(())
}

// PATCH_MODULE_PATH only exposes module-specific paths.
fn reject_patch_parent<R: Read + Seek>(linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    if linker.classes.target_release() >= 9 {
        let standard = Builtin::Compiler(StandardLocation);
        let class = linker.classes.load_builtin(standard);
        code.extend([
            W::Call(linker.initialize(class)),
            W::LocalGet(1),
            W::GlobalGet(linker.object_constant(standard, "PATCH_MODULE_PATH").index),
            W::RefEq,
            W::If(BlockType::Empty),
        ]);
        code.extend(exceptions::throw_new(linker.exception(Builtin::UnsupportedOperationException)));
        code.push(W::End);
    }
}

fn set_location<R: Read + Seek>(
    paths: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const RESULT: u32 = 3;
    const ITERATOR: u32 = 4;
    const ITEM: u32 = 5;
    let manager = linker.classes.load_builtin(MANAGER);
    reject_patch_parent(linker, code);
    nonnull(1, linker, code);
    initialize_locations(0, linker, code);
    code.extend([W::LocalGet(2), W::RefIsNull, W::If(BlockType::Empty)]);
    field(manager, LOCATIONS, 0, code);
    code.extend([
        W::LocalGet(1),
        W::Call(virtual_call(
            MAP,
            "remove",
            "(Ljava/lang/Object;)Ljava/lang/Object;",
            linker,
        )?),
        W::Drop,
    ]);
    modules::reset(linker, code)?;
    code.extend([W::Return, W::End]);
    let list = ListBuilder::new(linker)?;
    let iteration = Iteration::new(linker)?;
    list.allocate(RESULT, code);
    iteration.begin(2, ITERATOR, code);
    code.push(W::LocalSet(ITEM));
    nonnull(ITEM, linker, code);
    let input = if paths { PATH } else { Builtin::File };
    let input_class = linker.classes.load_builtin(input);
    code.push(W::LocalGet(ITEM));
    linker.checked_cast(input_class, ITEM, code);
    code.extend([
        W::Call(virtual_call(
            input,
            if paths { "toString" } else { "getPath" },
            STR,
            linker,
        )?),
        W::LocalSet(ITEM),
    ]);
    list.append(RESULT, ITEM, code);
    iteration.finish(code);

    let location = Builtin::Compiler(FileManagerLocation);
    code.extend([
        W::LocalGet(1),
        W::Call(virtual_call(location, "isOutputLocation", "()Z", linker)?),
        W::If(BlockType::Empty),
        W::LocalGet(RESULT),
        W::Call(virtual_call(LIST, "size", "()I", linker)?),
        W::I32Const(1),
        W::I32Ne,
        W::If(BlockType::Empty),
    ]);
    let count = concat::word("output location requires exactly one path", linker);
    exceptions::throw_new_with_message(
        linker.exception(Builtin::IllegalArgumentException),
        W::Call(count),
        code,
    );
    code.extend([
        W::End,
        W::LocalGet(RESULT),
        W::I32Const(0),
        W::Call(list_get(linker)?),
        W::LocalSet(ITEM),
    ]);
    file_from_string(ITEM, ITERATOR, linker, code)?;
    code.extend([
        W::Call(virtual_call(Builtin::File, "isDirectory", "()Z", linker)?),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    exceptions::throw_new_with_message(
        linker.exception(Builtin::IOException),
        W::LocalGet(ITEM),
        code,
    );
    code.extend([W::End, W::End]);
    store_location(RESULT, linker, code)?;
    Ok(vec![PAYLOAD; 3])
}

fn store_location<R: Read + Seek>(
    result: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let standard = Builtin::Compiler(StandardLocation);
    let location = linker.classes.load_builtin(standard);
    let chars = linker.classes.load("[C")?;
    let array = linker.classes.load("[Ljava/lang/Object;")?;
    let string = linker.runtime_string();
    code.extend([
        W::Call(linker.initialize(location)),
        W::LocalGet(1),
        W::GlobalGet(linker.object_constant(standard, "CLASS_PATH").index),
        W::RefEq,
        W::If(BlockType::Empty),
        W::LocalGet(result),
        W::Call(virtual_call(LIST, "toArray", "()[Ljava/lang/Object;", linker)?),
        W::RefCastNonNull(HeapType::Concrete(array)),
        W::I32Const(i32::from(linker.classes.target_release())),
        W::I32Const(0),
        W::ArrayNewDefault(chars),
        W::StructNewDefault(string),
        W::Call(linker.import(Import::ExpandJavaCompilerClassPath)),
        W::Call(static_call(
            Builtin::Streams(streams::Class::Arrays),
            "asList",
            "([Ljava/lang/Object;)Ljava/util/List;",
            linker,
        )?),
        W::LocalSet(result),
        W::End,
    ]);
    put_location(result, linker, code)?;
    modules::reset(linker, code)
}

fn put_location<R: Read + Seek>(
    result: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let manager = linker.classes.load_builtin(MANAGER);
    field(manager, LOCATIONS, 0, code);
    code.extend([
        W::LocalGet(1),
        W::LocalGet(result),
        W::Call(virtual_call(
            MAP,
            "put",
            "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
            linker,
        )?),
        W::Drop,
    ]);
    Ok(())
}

pub(super) fn list_get<R: Read + Seek>(linker: &mut Linker<R>) -> Result<u32> {
    virtual_call(
        Builtin::Collections(collections::Class::List),
        "get",
        "(I)Ljava/lang/Object;",
        linker,
    )
}

pub(super) const CLASS_LOADER: &str =
    "(Ljavax/tools/JavaFileManager$Location;)Ljava/lang/ClassLoader;";

fn class_loader<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    input::require_package_location(linker, code)?;
    get_paths(0, W::LocalGet(1), linker, code)?;
    url_loader(2, 3, 4, 5, linker, code)?;
    Ok(vec![PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32])
}

fn service_loader<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const PATHS: u32 = 3;
    const NAMES: u32 = 4;
    const TEMP: u32 = 5;
    const ITER: u32 = 6;
    const URLS: u32 = 7;
    const INDEX: u32 = 8;
    const EXPLICIT: u32 = 9;
    nonnull(1, linker, code);
    nonnull(2, linker, code);
    let location = Builtin::Compiler(FileManagerLocation);
    let string = linker.runtime_string();
    let chars = linker.classes.load("[C")?;
    let array = linker.classes.load("[Ljava/lang/Object;")?;
    let as_list = static_call(Builtin::Streams(streams::Class::Arrays), "asList",
        "([Ljava/lang/Object;)Ljava/util/List;", linker)?;
    code.extend([
        W::LocalGet(1),
        W::Call(virtual_call(location, "isModuleOrientedLocation", "()Z", linker)?),
        W::If(BlockType::Empty),
    ]);
    get_paths(0, W::LocalGet(1), linker, code)?;
    code.push(W::LocalSet(PATHS));
    nonnull(PATHS, linker, code);
    code.extend([
        W::LocalGet(PATHS),
        W::Call(virtual_call(Builtin::Collections(collections::Class::Collection),
            "toArray", "()[Ljava/lang/Object;", linker)?),
        W::RefCastNonNull(HeapType::Concrete(array)),
        W::I32Const(i32::from(linker.classes.target_release())),
        W::LocalGet(2),
        W::Call(virtual_call(Builtin::Class, "getName", STR, linker)?),
        W::LocalSet(TEMP),
    ]);
    code.extend(standard::text(TEMP, string, chars));
    code.extend([
        W::StructNewDefault(string),
        W::Call(linker.import(Import::JavaCompilerResolveServices)),
        W::LocalSet(INDEX), // Zero on success, ready for URL array construction.
        W::LocalSet(TEMP), W::LocalSet(EXPLICIT), W::LocalSet(NAMES), W::LocalSet(PATHS),
        W::LocalGet(TEMP), W::RefIsNull, W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(TEMP), W::RefCastNonNull(HeapType::Concrete(chars)),
        W::StructNew(string), W::LocalSet(TEMP),
    ]);
    use crate::wasm::archive_runtime::compiler_modules as abi;
    for (kind, exception) in [
        (abi::RESOLUTION_ERROR, Builtin::ModuleResolutionException),
        (abi::LAYER_ERROR, Builtin::LayerInstantiationException),
    ] {
        code.extend([W::LocalGet(INDEX), W::I32Const(kind), W::I32Eq, W::If(BlockType::Empty)]);
        exceptions::throw_new_with_message(linker.exception(exception), W::LocalGet(TEMP), code);
        code.push(W::End);
    }
    exceptions::throw_new_with_message(linker.exception(Builtin::ModuleFindException),
        W::LocalGet(TEMP), code);
    code.extend([
        W::End, W::LocalGet(EXPLICIT), W::Call(as_list), W::LocalSet(EXPLICIT),
        W::LocalGet(NAMES), W::Call(as_list), W::LocalSet(NAMES),
        W::LocalGet(PATHS), W::Call(as_list),
    ]);
    url_loader(PATHS, ITER, URLS, INDEX, linker, code)?;
    code.push(W::LocalSet(URLS));
    crate::wasm::bytecode::services::check_compiler_access(2, TEMP, linker, code)?;
    crate::wasm::bytecode::services::compiler_module_loader(2, URLS, NAMES, EXPLICIT, TEMP, linker, code);
    code.extend([W::Return, W::End]);
    crate::wasm::bytecode::services::check_compiler_access(2, TEMP, linker, code)?;
    code.extend([
        W::LocalGet(2),
        W::LocalGet(0),
        W::LocalGet(1),
        W::Call(virtual_call(Builtin::Compiler(JavaFileManager), "getClassLoader", CLASS_LOADER, linker)?),
        W::Call(static_call(
            Builtin::Services(crate::wasm::bytecode::services::Class::Loader),
            "load",
            "(Ljava/lang/Class;Ljava/lang/ClassLoader;)Ljava/util/ServiceLoader;",
            linker,
        )?),
    ]);
    Ok(vec![PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32, PAYLOAD])
}

fn url_loader<R: Read + Seek>(
    paths: u32, iter: u32, urls: u32, index: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    use crate::wasm::bytecode::http;
    let array = linker.classes.load("[Ljava/net/URL;")?;
    code.extend([
        W::LocalTee(paths),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::RefNull(NULL_REF),
        W::Return,
        W::End,
        W::LocalGet(paths),
        W::Call(virtual_call(
            Builtin::Collections(collections::Class::Collection),
            "size",
            "()I",
            linker,
        )?),
        W::ArrayNewDefault(array),
        W::LocalSet(urls),
    ]);
    let iteration = Iteration::new(linker)?;
    iteration.begin(paths, iter, code);
    path_from_string(linker, code)?;
    code.extend([
        W::Call(virtual_call(PATH, "toUri", "()Ljava/net/URI;", linker)?),
        W::Call(virtual_call(
            Builtin::Http(http::Class::Uri),
            "toURL",
            "()Ljava/net/URL;",
            linker,
        )?),
        W::LocalSet(paths),
        W::LocalGet(urls),
        W::RefCastNonNull(HeapType::Concrete(array)),
        W::LocalGet(index),
        W::LocalGet(paths),
        W::ArraySet(array),
        W::LocalGet(index),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(index),
    ]);
    iteration.finish(code);
    code.extend([
        W::LocalGet(urls),
        W::Call(static_call(
            Builtin::UrlClassLoader,
            "newInstance",
            "([Ljava/net/URL;)Ljava/net/URLClassLoader;",
            linker,
        )?),
    ]);
    Ok(())
}

fn get_location<R: Read + Seek>(
    paths: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const INPUT: u32 = 2;
    const RESULT: u32 = 3;
    const ITERATOR: u32 = 4;
    const ITEM: u32 = 5;
    reject_patch_parent(linker, code);
    nonnull(1, linker, code);
    get_paths(0, W::LocalGet(1), linker, code)?;
    code.extend([
        W::LocalTee(INPUT),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::RefNull(NULL_REF),
        W::Return,
        W::End,
    ]);
    if linker.classes.target_release() >= 9 {
        let standard = Builtin::Compiler(StandardLocation);
        code.extend([
            W::LocalGet(1),
            W::GlobalGet(linker.object_constant(standard, "MODULE_SOURCE_PATH").index),
            W::RefEq,
            W::If(BlockType::Empty),
            W::LocalGet(INPUT),
            W::Call(virtual_call(Builtin::Collections(collections::Class::Collection),
                "isEmpty", "()Z", linker)?),
            W::If(BlockType::Empty),
        ]);
        exceptions::throw_new_with_message(
            linker.exception(Builtin::IllegalStateException),
            W::Call(concat::word("paths not available", linker)),
            code,
        );
        code.extend([W::End, W::End]);
    }
    let list = ListBuilder::new(linker)?;
    let iteration = Iteration::new(linker)?;
    list.allocate(RESULT, code);
    iteration.begin(INPUT, ITERATOR, code);
    if paths {
        path_from_string(linker, code)?;
    } else {
        code.push(W::LocalSet(ITEM));
        file_from_string(ITEM, 6, linker, code)?;
    }
    code.push(W::LocalSet(ITEM));
    list.append(RESULT, ITEM, code);
    iteration.finish(code);
    code.extend([
        W::LocalGet(RESULT),
        W::Call(static_call(
            Builtin::Collections(collections::Class::Collections),
            "unmodifiableList",
            "(Ljava/util/List;)Ljava/util/List;",
            linker,
        )?),
    ]);
    Ok(vec![PAYLOAD; 5])
}

pub(super) fn task_locations<R: Read + Seek>(
    manager: u32,
    temporary: u32,
    array: u32,
    string: u32,
    chars: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let location = Builtin::Compiler(StandardLocation);
    let location_class = linker.classes.load_builtin(location);
    code.push(W::Call(linker.initialize(location_class)));
    let to_array = virtual_call(
        Builtin::Collections(collections::Class::Collection),
        "toArray",
        "()[Ljava/lang/Object;",
        linker,
    )?;
    for name in ["CLASS_PATH", "MODULE_PATH", "PATCH_MODULE_PATH"] {
        if name != "CLASS_PATH" && linker.classes.target_release() < 11 {
            code.push(W::RefNull(HeapType::Concrete(array)));
            continue;
        }
        let key = linker.object_constant(location, name).index;
        get_paths(manager, W::GlobalGet(key), linker, code)?;
        code.extend([
            W::LocalTee(temporary),
            W::RefIsNull,
            W::If(BlockType::Result(PAYLOAD)),
            W::RefNull(NULL_REF),
            W::Else,
            W::LocalGet(temporary),
            W::Call(to_array),
            W::End,
            W::RefCastNullable(HeapType::Concrete(array)),
        ]);
    }
    let output = linker.object_constant(location, "CLASS_OUTPUT").index;
    get_paths(manager, W::GlobalGet(output), linker, code)?;
    code.extend([
        W::LocalTee(temporary),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        W::RefNull(NULL_REF),
        W::Else,
        W::LocalGet(temporary),
        W::I32Const(0),
        W::Call(list_get(linker)?),
        W::LocalSet(temporary),
    ]);
    code.extend(standard::text(temporary, string, chars));
    code.extend([W::End, W::RefCastNullable(HeapType::Concrete(chars))]);
    Ok(())
}

fn for_output<R: Read + Seek>(
    resource: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const ROOT: u32 = 5;
    const RELATIVE: u32 = 6;
    const RESULT: u32 = 7;
    for local in [1, 2, 3] {
        nonnull(local, linker, code);
    }
    let location = Builtin::Compiler(FileManagerLocation);
    code.extend([
        W::LocalGet(1),
        W::Call(virtual_call(location, "isOutputLocation", "()Z", linker)?),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    exceptions::throw_new_with_message(
        linker.exception(Builtin::IllegalArgumentException),
        W::Call(concat::word("location is not an output location", linker)),
        code,
    );
    code.push(W::End);
    if resource {
        resource_output(linker, code)?;
    } else {
        let kind = linker.classes.load_builtin(KIND);
        field(kind, 1, 3, code);
        code.extend([W::I32Const(1), W::I32GtU, W::If(BlockType::Empty)]);
        exceptions::throw_new_with_message(
            linker.exception(Builtin::IllegalArgumentException),
            W::Call(concat::word("expected a class or source file kind", linker)),
            code,
        );
        code.extend([
            W::End,
            W::LocalGet(2),
            W::I32Const(i32::from(b'.')),
            W::I32Const(i32::from(b'/')),
            W::Call(virtual_call(
                Builtin::String,
                "replace",
                "(CC)Ljava/lang/String;",
                linker,
            )?),
        ]);
        field(kind, file_objects::JAVA_FILE_EXTENSION, 3, code);
        code.push(W::Call(linker.concatenate_strings(2)));
    }
    path_from_string(linker, code)?;
    code.push(W::LocalSet(RELATIVE));
    get_paths(0, W::LocalGet(1), linker, code)?;
    code.extend([
        W::LocalTee(ROOT),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(RELATIVE),
        W::Call(virtual_call(PATH, "getFileName", PATH_RESULT, linker)?),
        W::LocalSet(RELATIVE),
    ]);
    let file = linker.classes.load_builtin(PATH_FILE);
    code.extend([
        W::LocalGet(4),
        W::RefTestNonNull(HeapType::Concrete(file)),
        W::If(BlockType::Empty),
    ]);
    field(file, FILE_PATH, 4, code);
    code.extend([
        W::Call(virtual_call(PATH, "getParent", PATH_RESULT, linker)?),
        W::LocalSet(ROOT),
        W::End,
        W::Else,
        W::LocalGet(ROOT),
        W::I32Const(0),
        W::Call(list_get(linker)?),
    ]);
    path_from_string(linker, code)?;
    code.extend([
        W::LocalSet(ROOT),
        W::End,
        W::LocalGet(ROOT),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        W::LocalGet(RELATIVE),
        W::Else,
        W::LocalGet(ROOT),
        W::LocalGet(RELATIVE),
        W::Call(virtual_call(
            PATH,
            "resolve",
            "(Ljava/nio/file/Path;)Ljava/nio/file/Path;",
            linker,
        )?),
        W::End,
        W::LocalSet(RESULT),
    ]);
    path_file(RESULT, 3, linker, code)?;
    Ok(vec![PAYLOAD; 3])
}

fn read_file<R: Read + Seek>(
    text: bool,
    archive: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let first = if text { 2 } else { 1 };
    let name = first;
    let body = first + 1;
    let status = first + 2;
    let result = first + 3;
    let charset = first + 4;
    let file = linker.classes.load_builtin(if archive {
        Builtin::Compiler(ArchiveFileObject)
    } else {
        PATH_FILE
    });
    let string = linker.runtime_string();
    let chars = linker.classes.load("[C")?;
    let bytes = linker.classes.load("[B")?;
    if archive {
        field(file, ARCHIVE_MEMBER, 0, code);
        code.push(W::LocalSet(name));
        field(file, input::ARCHIVE_TOKEN, 0, code);
        code.extend([
            W::RefAsNonNull,
            W::I32Const(0),
            W::ArrayNewDefault(bytes),
            W::Call(linker.import(Import::ReadJavaCompilerArchiveMember)),
            W::LocalTee(body),
            W::RefIsNull,
            W::If(BlockType::Empty),
        ]);
    } else {
        field(file, FILE_PATH, 0, code);
        code.extend([
            W::Call(virtual_call(PATH, "toString", STR, linker)?),
            W::LocalSet(name),
        ]);
        code.extend(standard::text(name, string, chars));
        code.extend([
            W::I32Const(i32::from(linker.classes.target_release())),
            W::I32Const(0),
            W::ArrayNewDefault(bytes),
            W::Call(linker.import(Import::ReadJavaCompilerFile)),
            W::LocalSet(body),
            W::LocalTee(status),
            W::I32Const(1),
            W::I32Eq,
            W::If(BlockType::Empty),
        ]);
        exceptions::throw_new_with_message(
            linker.exception(Builtin::FileNotFoundException),
            W::LocalGet(name),
            code,
        );
        code.extend([W::End, W::LocalGet(status), W::If(BlockType::Empty)]);
    }
    exceptions::throw_new_with_message(
        linker.exception(Builtin::IOException),
        W::LocalGet(name),
        code,
    );
    code.push(W::End);
    if text {
        field(
            file,
            if archive {
                input::ARCHIVE_CHARSET
            } else {
                FILE_CHARSET
            },
            0,
            code,
        );
        code.extend([
            W::LocalSet(charset),
            W::StructNewDefault(string),
            W::LocalSet(result),
            W::LocalGet(charset),
            W::RefIsNull,
            W::If(BlockType::Empty),
            W::LocalGet(result),
            W::LocalGet(body),
            W::Call(file_objects::constructor(
                Builtin::String,
                "([B)V",
                OBJECT,
                linker,
            )?),
            W::Else,
            W::LocalGet(result),
            W::LocalGet(body),
            W::LocalGet(charset),
            W::Call(file_objects::constructor(
                Builtin::String,
                "([BLjava/nio/charset/Charset;)V",
                OBJECT,
                linker,
            )?),
            W::End,
        ]);
    } else {
        let stream = Builtin::ByteArrayInputStream;
        let class = linker.builtin_instance(stream);
        code.extend([
            W::StructNewDefault(class),
            W::LocalTee(result),
            W::LocalGet(body),
            W::Call(file_objects::constructor(stream, "([B)V", OBJECT, linker)?),
        ]);
    }
    code.push(W::LocalGet(result));
    let mut locals = vec![PAYLOAD, PAYLOAD, ValType::I32, PAYLOAD];
    if text {
        locals.push(PAYLOAD);
    }
    Ok(locals)
}

fn open_output<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let object = linker.classes.load_builtin(PATH_FILE);
    let stream = Builtin::NioPath(path::Class::FileOutput);
    let class = linker.builtin_instance(stream);
    field(object, FILE_PATH, 0, code);
    code.extend([
        W::Call(virtual_call(PATH, "toFile", FILE_RESULT, linker)?),
        W::LocalTee(1),
        W::Call(virtual_call(
            Builtin::File,
            "getParentFile",
            FILE_RESULT,
            linker,
        )?),
        W::LocalTee(2),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(2),
        W::Call(virtual_call(Builtin::File, "mkdirs", "()Z", linker)?),
        W::Drop,
        W::End,
        W::StructNewDefault(class),
        W::LocalTee(3),
        W::LocalGet(1),
        W::Call(file_objects::constructor(
            stream,
            "(Ljava/io/File;)V",
            OBJECT,
            linker,
        )?),
        W::LocalGet(3),
    ]);
    Ok(vec![PAYLOAD; 3])
}

// Compose a resource path without allowing an absolute path or dot segments
// to discard the package prefix.
fn resource_output<R: Read + Seek>(l: &mut Linker<R>, c: &mut Vec<W<'static>>) -> Result<()> {
    use W::*;
    let text = Builtin::String;
    let empty = virtual_call(text, "isEmpty", "()Z", l)?;
    c.extend([LocalGet(3), Call(empty)]);
    for (method, pattern) in [("startsWith", "/"), ("contains", ":"), ("contains", "\\")] {
        let sig = if method == "contains" { "(Ljava/lang/CharSequence;)Z" } else { "(Ljava/lang/String;)Z" };
        c.extend([LocalGet(3),Call(concat::word(pattern,l)),Call(virtual_call(text,method,sig,l)?),I32Or]);
    }
    c.extend([Call(concat::word("/",l)),LocalGet(3),Call(concat::word("/",l)),Call(l.concatenate_strings(3)),LocalSet(6)]);
    for pattern in ["/../","/./","//"] {
        c.extend([LocalGet(6),Call(concat::word(pattern,l)),Call(virtual_call(text,"contains","(Ljava/lang/CharSequence;)Z",l)?),I32Or]);
    }
    c.push(If(BlockType::Empty));
    exceptions::throw_new_with_message(l.exception(Builtin::IllegalArgumentException),LocalGet(3),c);
    c.extend([End,LocalGet(2),Call(empty),If(BlockType::Result(PAYLOAD)),LocalGet(3),Else,
        LocalGet(2),I32Const(46),I32Const(47),Call(virtual_call(text,"replace","(CC)Ljava/lang/String;",l)?),
        Call(concat::word("/",l)),LocalGet(3),Call(l.concatenate_strings(3)),End]);
    file_kind(3,l,c)?;
    c.push(LocalSet(3));
    Ok(())
}
