//! Compilation tasks, source snapshots, and Java file manager callbacks.

mod selected;

use anyhow::Context;
use wasm_encoder::{HeapType, RefType};

use crate::java::classfile::{BRIDGE, SYNTHETIC};

use super::{
    super::{boxing::Primitive, collections, documents::nonnull, writers},
    *,
};

pub(super) const DOCUMENTATION_TASK: &str = "(Ljava/io/Writer;Ljavax/tools/JavaFileManager;Ljavax/tools/DiagnosticListener;Ljava/lang/Class;Ljava/lang/Iterable;Ljava/lang/Iterable;)Ljavax/tools/DocumentationTool$DocumentationTask;";
pub(super) const GET_TASK: &str = "(Ljava/io/Writer;Ljavax/tools/JavaFileManager;Ljavax/tools/DiagnosticListener;Ljava/lang/Iterable;Ljava/lang/Iterable;Ljava/lang/Iterable;)Ljavax/tools/JavaCompiler$CompilationTask;";
pub(super) const FILE_FOR_OUTPUT: &str = "(Ljavax/tools/JavaFileManager$Location;Ljava/lang/String;Ljavax/tools/JavaFileObject$Kind;Ljavax/tools/FileObject;)Ljavax/tools/JavaFileObject;";

pub(super) const FIELDS: &[ValType] = &[PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32, PAYLOAD, PAYLOAD, PAYLOAD];
const WRITER: u32 = 0;
const MANAGER: u32 = 1;
const LISTENER: u32 = 2;
const OPTIONS: u32 = 3;
const UNITS: u32 = 4;
const USED: u32 = 5;
const MODULE_NAMES: u32 = 6;
const MODEL: u32 = 7;
const SNAPSHOT: u32 = 8;
const SOURCE_FILE: Builtin = Builtin::Compiler(JavaFileObject);
const FILE: Builtin = Builtin::Compiler(FileObject);
const FILE_MANAGER: Builtin = Builtin::Compiler(JavaFileManager);

pub(super) fn locations(release: u16) -> &'static [&'static str] {
    let old = &[
        "CLASS_OUTPUT",
        "SOURCE_OUTPUT",
        "CLASS_PATH",
        "SOURCE_PATH",
        "ANNOTATION_PROCESSOR_PATH",
        "PLATFORM_CLASS_PATH",
        "NATIVE_HEADER_OUTPUT",
    ];
    let modular = &[
        "CLASS_OUTPUT",
        "SOURCE_OUTPUT",
        "CLASS_PATH",
        "SOURCE_PATH",
        "ANNOTATION_PROCESSOR_PATH",
        "ANNOTATION_PROCESSOR_MODULE_PATH",
        "PLATFORM_CLASS_PATH",
        "NATIVE_HEADER_OUTPUT",
        "MODULE_SOURCE_PATH",
        "UPGRADE_MODULE_PATH",
        "SYSTEM_MODULES",
        "MODULE_PATH",
        "PATCH_MODULE_PATH",
    ];
    if release < 9 { old } else { modular }
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Get,
    Call,
    Bridge,
    Locale,
    Configure(bool),
    Analyze,
    Model,
    Generate,
    LocationFor,
    LocationName,
    LocationKind(bool),
}

impl Method {
    pub fn access(self, class: Class) -> u16 {
        PUBLIC
            | match (self, class) {
                (Self::LocationFor, _) => STATIC,
                (Self::Bridge, _) => BRIDGE | SYNTHETIC,
                (Self::LocationKind(false), FileManagerLocation) => 0,
                (
                    _,
                    DocumentationTool | DocumentationTask | JavaCompiler | CompilationTask | JavacTask
                    | FileManagerLocation,
                ) => ABSTRACT,
                _ => 0,
            }
    }

    pub fn since(self) -> u16 {
        match self {
            Self::Configure(true) | Self::LocationKind(false) => 9,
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
            Self::Get => get_task(class == JavadocTool, linker, code),
            Self::Call if class == JavadocTask => document(linker, code),
            Self::Call | Self::Generate => call_task(matches!(self, Self::Generate), linker, code),
            Self::Analyze | Self::Model => analyze(matches!(self, Self::Analyze), linker, code),
            Self::Bridge => {
                code.extend([
                    W::LocalGet(0),
                    W::Call(virtual_call(
                        Builtin::Compiler(if class == JavadocTask {
                            DocumentationTask
                        } else {
                            CompilationTask
                        }),
                        "call",
                        "()Ljava/lang/Boolean;",
                        linker,
                    )?),
                ]);
                Ok(vec![])
            }
            Self::Locale => {
                check_unused(class, false, linker, code);
                Ok(vec![])
            }
            Self::Configure(modules) => {
                nonnull(1, linker, code);
                check_unused(class, false, linker, code);
                let iterator = Iteration::new(linker)?;
                reject_nonempty(
                    1,
                    &iterator,
                    if modules {
                        "additional root modules are unavailable"
                    } else {
                        "annotation processing is unavailable"
                    },
                    linker,
                    code,
                );
                Ok(vec![])
            }
            Self::LocationFor => location_for(linker, code),
            Self::LocationName if class == NamedLocation => {
                field(
                    linker.builtin_instance(Builtin::Compiler(NamedLocation)),
                    0,
                    0,
                    code,
                );
                Ok(vec![])
            }
            Self::LocationName => {
                code.extend([
                    W::LocalGet(0),
                    W::Call(virtual_call(Builtin::Enum, "name", STR, linker)?),
                ]);
                Ok(vec![])
            }
            Self::LocationKind(output) => {
                if matches!(class, FileManagerLocation | NamedLocation) {
                    code.extend([
                        W::LocalGet(0),
                        W::Call(virtual_call(
                            Builtin::Compiler(FileManagerLocation),
                            "getName",
                            STR,
                            linker,
                        )?),
                    ]);
                    if output {
                        code.extend([
                            W::Call(concat::word("_OUTPUT", linker)),
                            W::Call(virtual_call(
                                Builtin::String,
                                "endsWith",
                                "(Ljava/lang/String;)Z",
                                linker,
                            )?),
                        ]);
                    } else {
                        // StandardLocation uses Matcher.matches() with a single MODULE word.
                        code.extend([
                            W::Call(concat::word("MODULE", linker)),
                            W::Call(linker.string_equals()),
                        ]);
                    }
                    return Ok(vec![]);
                }
                ordinal(0, linker, code);
                if class == DocumentationLocation {
                    code.push(W::I32Eqz);
                    return Ok(vec![]);
                }
                if output {
                    let header = if linker.classes.target_release() < 9 {
                        6
                    } else {
                        7
                    };
                    code.extend([
                        W::LocalTee(1),
                        W::I32Const(2),
                        W::I32LtU,
                        W::LocalGet(1),
                        W::I32Const(header),
                        W::I32Eq,
                        W::I32Or,
                    ]);
                } else {
                    code.extend([
                        W::LocalTee(1),
                        W::I32Const(5),
                        W::I32Eq,
                        W::LocalGet(1),
                        W::I32Const(8),
                        W::I32GeU,
                        W::I32Or,
                    ]);
                }
                Ok(vec![ValType::I32])
            }
        }
    }
}

pub(super) struct Iteration {
    iterator: u32,
    next: u32,
    more: u32,
}

impl Iteration {
    pub(super) fn new<R: Read + Seek>(linker: &mut Linker<R>) -> Result<Self> {
        use collections::Class::{Iterable, Iterator};
        Ok(Self {
            iterator: virtual_call(
                Builtin::Collections(Iterable),
                "iterator",
                "()Ljava/util/Iterator;",
                linker,
            )?,
            next: virtual_call(
                Builtin::Collections(Iterator),
                "next",
                "()Ljava/lang/Object;",
                linker,
            )?,
            more: virtual_call(Builtin::Collections(Iterator), "hasNext", "()Z", linker)?,
        })
    }

    pub(super) fn begin(&self, iterable: u32, iterator: u32, code: &mut Vec<W<'static>>) {
        code.extend([
            W::Block(BlockType::Empty),
            W::LocalGet(iterable),
            W::RefIsNull,
            W::BrIf(0),
            W::LocalGet(iterable),
            W::Call(self.iterator),
            W::LocalSet(iterator),
            W::Loop(BlockType::Empty),
            W::LocalGet(iterator),
            W::Call(self.more),
            W::I32Eqz,
            W::BrIf(1),
            W::LocalGet(iterator),
            W::Call(self.next),
        ]);
    }

    pub(super) fn finish(&self, code: &mut Vec<W<'static>>) {
        code.extend([W::Br(0), W::End, W::End]);
    }
}

fn reject_nonempty<R: Read + Seek>(
    input: u32,
    iterator: &Iteration,
    reason: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.extend([
        W::Block(BlockType::Empty),
        W::LocalGet(input),
        W::RefIsNull,
        W::BrIf(0),
        W::LocalGet(input),
        W::Call(iterator.iterator),
        W::Call(iterator.more),
        W::I32Eqz,
        W::BrIf(0),
    ]);
    let message = concat::word(reason, linker);
    exceptions::throw_new_with_message(
        linker.exception(Builtin::UnsupportedOperationException),
        W::Call(message),
        code,
    );
    code.push(W::End);
}

pub(super) struct ListBuilder {
    class: u32,
    init: u32,
    add: u32,
    array: u32,
}

impl ListBuilder {
    pub(super) fn new<R: Read + Seek>(linker: &mut Linker<R>) -> Result<Self> {
        let list = Builtin::Collections(collections::Class::ArrayList);
        Ok(Self {
            class: linker.builtin_instance(list),
            init: file_objects::constructor(list, "()V", OBJECT, linker)?,
            add: virtual_call(list, "add", "(Ljava/lang/Object;)Z", linker)?,
            array: virtual_call(list, "toArray", "()[Ljava/lang/Object;", linker)?,
        })
    }

    pub(super) fn allocate(&self, local: u32, code: &mut Vec<W<'static>>) {
        code.extend([
            W::StructNewDefault(self.class),
            W::LocalTee(local),
            W::Call(self.init),
        ]);
    }

    pub(super) fn append(&self, list: u32, item: u32, code: &mut Vec<W<'static>>) {
        code.extend([
            W::LocalGet(list),
            W::LocalGet(item),
            W::Call(self.add),
            W::Drop,
        ]);
    }

    pub(super) fn store_array(&self, list: u32, output: u32, code: &mut Vec<W<'static>>) {
        code.extend([W::LocalGet(list), W::Call(self.array), W::LocalSet(output)]);
    }
}

fn get_task<R: Read + Seek>(
    docs: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const LIST: u32 = 7;
    const ITERATOR: u32 = 8;
    const ITEM: u32 = 9;
    const OPTION_ARRAY: u32 = 10;
    const UNIT_ARRAY: u32 = 11;
    const ERROR: u32 = 12;
    const SELECTED: u32 = 13;
    let string = linker.runtime_string();
    let chars = linker.classes.load("[C")?;
    let unit = linker.classes.load_builtin(SOURCE_FILE);
    let get_kind = virtual_call(
        SOURCE_FILE,
        "getKind",
        "()Ljavax/tools/JavaFileObject$Kind;",
        linker,
    )?;
    let kind = Builtin::Compiler(JavaFileKind);
    let kind_class = linker.classes.load_builtin(kind);
    let iterator = Iteration::new(linker)?;
    let list = ListBuilder::new(linker)?;
    let array = linker
        .classes
        .reference_array()
        .context("Java compiler argument array")?;

    if !docs {
        // Even callers without an explicit manager need a place to retain
        // locations set by options until CompilationTask.call().
        code.extend([
            W::LocalGet(2),
            W::RefIsNull,
            W::If(BlockType::Empty),
            W::LocalGet(0),
            W::LocalGet(3),
            W::RefNull(NULL_REF),
            W::RefNull(NULL_REF),
            W::Call(virtual_call(
                Builtin::Compiler(JavaCompiler),
                "getStandardFileManager",
                GET_STANDARD_MANAGER,
                linker,
            )?),
            W::LocalSet(2),
            W::End,
        ]);
    }
    list.allocate(LIST, code);
    iterator.begin(if docs { 5 } else { 4 }, ITERATOR, code);
    linker.checked_cast(string, ITEM, code);
    code.push(W::LocalSet(ITEM));
    nonnull(ITEM, linker, code);
    if !docs {
        // Compiler flags take priority. Their operands must not be offered
        // to an application file manager as independent options.
        for flag in [
            "-source", "-target", "--source", "--target", "--release", "--add-modules", "--module", "-m",
        ] {
            code.extend([
                W::LocalGet(ITEM),
                W::Call(concat::word(flag, linker)),
                W::Call(linker.string_equals()),
                W::If(BlockType::Empty),
            ]);
            list.append(LIST, ITEM, code);
            code.extend([
                W::LocalGet(ITERATOR),
                W::Call(iterator.more),
                W::I32Eqz,
                W::BrIf(2),
                W::LocalGet(ITERATOR),
                W::Call(iterator.next),
                W::LocalSet(ITEM),
            ]);
            nonnull(ITEM, linker, code);
            if matches!(flag, "--module" | "-m") {
                code.extend([W::LocalGet(ITEM), W::LocalSet(SELECTED)]);
            }
            list.append(LIST, ITEM, code);
            code.extend([W::Br(1), W::End]);
        }
        code.push(W::Block(BlockType::Empty));
        code.extend([
            W::LocalGet(ITEM),
            W::Call(concat::word("--module=", linker)),
            W::Call(virtual_call(Builtin::String, "startsWith", "(Ljava/lang/String;)Z", linker)?),
            W::If(BlockType::Empty),
            W::LocalGet(ITEM),
            W::I32Const(9),
            W::Call(virtual_call(Builtin::String, "substring", "(I)Ljava/lang/String;", linker)?),
            W::LocalSet(SELECTED),
            W::Br(1),
            W::End,
        ]);
        for flag in [
            "--source=", "--target=", "--release=", "--add-modules=", "-parameters", "-proc:none",
            "--enable-preview",
        ] {
            code.extend([
                W::LocalGet(ITEM),
                W::Call(concat::word(flag, linker)),
                W::Call(if flag.ends_with('=') {
                    virtual_call(Builtin::String, "startsWith", "(Ljava/lang/String;)Z", linker)?
                } else {
                    linker.string_equals()
                }),
                W::BrIf(0),
            ]);
        }
        code.extend([
            W::LocalGet(2),
            W::LocalGet(ITEM),
            W::LocalGet(ITERATOR),
            W::Call(virtual_call(
                FILE_MANAGER,
                "handleOption",
                "(Ljava/lang/String;Ljava/util/Iterator;)Z",
                linker,
            )?),
            W::BrIf(1),
            W::End,
        ]);
    }
    list.append(LIST, ITEM, code);
    iterator.finish(code);
    if !docs {
        // StandardJavaFileManager handles -h and also allows setting the
        // location directly. Send the resulting path to the compiler.
        code.extend([W::LocalGet(2), W::LocalSet(ERROR)]);
        forwarding::unwrap_manager(ERROR, linker, code);
        let standard = linker.classes.load_builtin(Builtin::Compiler(JavacFileManager));
        let location = Builtin::Compiler(StandardLocation);
        let ty = linker.classes.load_builtin(location);
        let key = linker.object_constant(location, "NATIVE_HEADER_OUTPUT").index;
        code.extend([
            W::LocalGet(ERROR), W::RefTestNonNull(HeapType::Concrete(standard)),
            W::If(BlockType::Empty), W::Call(linker.initialize(ty)),
        ]);
        manager::get_paths(ERROR, W::GlobalGet(key), linker, code)?;
        code.extend([
            W::LocalTee(ERROR), W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty),
            W::Call(concat::word("-h", linker)), W::LocalSet(ITEM),
        ]);
        list.append(LIST, ITEM, code);
        code.extend([
            W::LocalGet(ERROR), W::I32Const(0), W::Call(manager::list_get(linker)?), W::LocalSet(ITEM),
        ]);
        list.append(LIST, ITEM, code);
        code.extend([W::End, W::End]);
    }
    list.store_array(LIST, OPTION_ARRAY, code);
    if docs {
        code.extend([
            W::LocalGet(4),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
        ]);
        code.extend(exceptions::throw_new(
            linker.exception(Builtin::UnsupportedOperationException),
        ));
        code.push(W::End);
    } else {
        reject_nonempty(
            5,
            &iterator,
            "class-name annotation processing is unavailable",
            linker,
            code,
        );
    }
    code.push(W::Call(linker.initialize(kind_class)));
    list.allocate(LIST, code);
    iterator.begin(6, ITERATOR, code);
    linker.checked_cast(unit, ITEM, code);
    code.push(W::LocalSet(ITEM));
    nonnull(ITEM, linker, code);
    code.extend([
        W::LocalGet(ITEM),
        W::Call(get_kind),
        W::GlobalGet(linker.object_constant(kind, "SOURCE").index),
        W::RefEq,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    let message = concat::word("Compilation unit is not of SOURCE kind", linker);
    exceptions::throw_new_with_message(
        linker.exception(Builtin::IllegalArgumentException),
        W::Call(message),
        code,
    );
    code.push(W::End);
    list.append(LIST, ITEM, code);
    iterator.finish(code);
    list.store_array(LIST, UNIT_ARRAY, code);

    if !docs {
        code.extend([
            W::LocalGet(OPTION_ARRAY),
            cast(array),
            W::I32Const(i32::from(linker.classes.target_release())),
            W::I32Const(0),
            W::ArrayNewDefault(chars),
            W::Call(linker.import(Import::ValidateJavaCompilationTask)),
            W::LocalTee(ERROR),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::LocalGet(ERROR),
            cast(chars),
            W::StructNew(string),
            W::LocalSet(ERROR),
        ]);
        exceptions::throw_new_with_message(
            linker.exception(Builtin::IllegalArgumentException),
            W::LocalGet(ERROR),
            code,
        );
        code.push(W::End);
        code.extend([W::LocalGet(2), W::LocalSet(ERROR)]);
        forwarding::unwrap_manager(ERROR, linker, code);
        manager::select_task_release(ERROR, OPTION_ARRAY, array, linker, code);
    }
    let task =
        linker.builtin_instance(Builtin::Compiler(if docs { JavadocTask } else { TaskImpl }));
    code.extend([
        W::LocalGet(1),
        W::LocalGet(2),
        W::LocalGet(3),
        W::LocalGet(OPTION_ARRAY),
        W::LocalGet(UNIT_ARRAY),
        W::I32Const(0),
        W::LocalGet(SELECTED),
        W::RefNull(NULL_REF),
        W::RefNull(NULL_REF),
        W::StructNew(task),
    ]);
    Ok(vec![PAYLOAD; 7])
}

fn check_unused<R: Read + Seek>(
    implementation: Class,
    consume: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let class = linker
        .classes
        .load_builtin(Builtin::Compiler(implementation));
    field(class, USED, 0, code);
    code.push(W::If(BlockType::Empty));
    code.extend(exceptions::throw_new(
        linker.exception(Builtin::IllegalStateException),
    ));
    code.push(W::End);
    if consume {
        code.extend([
            W::LocalGet(0),
            cast(class),
            W::I32Const(1),
            W::StructSet {
                struct_type_index: class,
                field_index: USED,
            },
        ]);
    }
}

fn cast(class: u32) -> W<'static> {
    W::RefCastNonNull(HeapType::Concrete(class))
}

struct Call {
    task: u32,
    array: u32,
    chars: u32,
    string: u32,
}

impl Call {
    const SOURCE_UNITS: u32 = 1;
    const TEXTS: u32 = 2;
    const INDEX: u32 = 3;
    const UNIT: u32 = 4;
    const OUTPUTS: u32 = 5;
    const MESSAGE: u32 = 6;
    const SOURCE: u32 = 7;
    const START: u32 = 8;
    const END: u32 = 9;
    const LINE: u32 = 10;
    const COLUMN: u32 = 11;
    const BYTECODE: u32 = 12;
    const STREAM: u32 = 13;
    const EXCEPTION: u32 = 14;
    const LOCATION_PATHS: u32 = 15;
    const DESTINATION: u32 = 16;
    const FILE_NAME: u32 = 17;
    const MODULE_PATHS: u32 = 18;
    const PATCH_PATHS: u32 = 19;
    const SOURCE_MODULES: u32 = 20;
    const SOURCE_TABLE: u32 = 21;
    const ENCODING: u32 = 22;
    const GENERATED: u32 = 23;

    fn locals() -> Vec<ValType> {
        vec![
            PAYLOAD,
            PAYLOAD,
            ValType::I32,
            PAYLOAD,
            ValType::Ref(RefType::EXTERNREF),
            PAYLOAD,
            ValType::I32,
            ValType::I64,
            ValType::I64,
            ValType::I64,
            ValType::I64,
            PAYLOAD,
            PAYLOAD,
            PAYLOAD,
            PAYLOAD,
            PAYLOAD,
            PAYLOAD,
            PAYLOAD,
            PAYLOAD,
            PAYLOAD,
            ValType::Ref(RefType::EXTERNREF),
            PAYLOAD,
            PAYLOAD,
        ]
    }

    fn sources<R: Read + Seek>(
        &self,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<()> {
        let name = virtual_call(FILE, "getName", STR, linker)?;
        let contents = virtual_call(
            FILE,
            "getCharContent",
            "(Z)Ljava/lang/CharSequence;",
            linker,
        )?;
        let to_string = linker.object_to_string()?;
        let archive_file = linker
            .classes
            .load_builtin(Builtin::Compiler(ArchiveFileObject));
        field(self.task, UNITS, 0, code);
        code.extend([
            W::LocalTee(Self::SOURCE_UNITS),
            cast(self.array),
            W::ArrayLen,
            W::I32Const(3),
            W::I32Mul,
            W::ArrayNewDefault(self.array),
            W::LocalSet(Self::TEXTS),
            W::Block(BlockType::Empty),
            W::Loop(BlockType::Empty),
            W::LocalGet(Self::INDEX),
            W::LocalGet(Self::SOURCE_UNITS),
            cast(self.array),
            W::ArrayLen,
            W::I32GeU,
            W::BrIf(1),
            W::LocalGet(Self::INDEX),
            W::LocalSet(Self::SOURCE),
            W::LocalGet(Self::SOURCE_UNITS),
            cast(self.array),
            W::LocalGet(Self::INDEX),
            W::ArrayGet(self.array),
            W::LocalSet(Self::UNIT),
        ]);
        if linker.classes.target_release() >= 11 {
            self.source_module(linker, code)?;
        }
        self.text_index(0, code);
        code.extend([
            W::LocalGet(Self::UNIT),
            W::RefTestNonNull(HeapType::Concrete(archive_file)),
            W::If(BlockType::Result(PAYLOAD)),
        ]);
        field(archive_file, manager::ARCHIVE_MEMBER, Self::UNIT, code);
        code.extend([
            W::Else,
            W::LocalGet(Self::UNIT),
            W::Call(name),
            W::End,
            W::LocalSet(Self::FILE_NAME),
        ]);
        nonnull(Self::FILE_NAME, linker, code);
        code.extend([W::LocalGet(Self::FILE_NAME), W::ArraySet(self.array)]);
        self.text_index(1, code);
        code.extend([
            W::LocalGet(Self::UNIT),
            W::I32Const(0),
            W::Call(contents),
            W::LocalSet(Self::MESSAGE),
        ]);
        nonnull(Self::MESSAGE, linker, code);
        code.extend([
            W::LocalGet(Self::MESSAGE),
            W::Call(to_string),
            W::ArraySet(self.array),
        ]);
        self.text_index(2, code);
        let path_file = linker.classes.load_builtin(manager::PATH_FILE);
        code.extend([
            W::LocalGet(Self::UNIT),
            W::RefTestNonNull(HeapType::Concrete(path_file)),
            W::If(BlockType::Result(PAYLOAD)),
            W::LocalGet(Self::FILE_NAME),
            W::Else,
            W::Call(concat::word("", linker)),
            W::End,
            W::ArraySet(self.array),
            W::LocalGet(Self::INDEX),
            W::I32Const(1),
            W::I32Add,
            W::LocalSet(Self::INDEX),
            W::Br(0),
            W::End,
            W::End,
        ]);
        Ok(())
    }

    // Keep the file manager in control of module membership. A null
    // location marks an input outside the selected source tree.
    fn source_module<R: Read + Seek>(
        &self,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<()> {
        use W::*;
        let location = Builtin::Compiler(StandardLocation);
        code.extend([
            LocalGet(Self::SOURCE_MODULES), RefIsNull, I32Eqz, If(BlockType::Empty),
            LocalGet(Self::SOURCE_MODULES), cast(self.array), LocalGet(Self::INDEX),
        ]);
        field(self.task, MANAGER, 0, code);
        code.extend([
            GlobalGet(linker.object_constant(location, "MODULE_SOURCE_PATH").index),
            LocalGet(Self::UNIT),
            Call(virtual_call(FILE_MANAGER, "getLocationForModule",
                "(Ljavax/tools/JavaFileManager$Location;Ljavax/tools/JavaFileObject;)Ljavax/tools/JavaFileManager$Location;", linker)?),
            LocalTee(Self::MESSAGE), RefIsNull, If(BlockType::Result(PAYLOAD)),
            Call(concat::word("", linker)), Else,
        ]);
        field(self.task, MANAGER, 0, code);
        code.extend([
            LocalGet(Self::MESSAGE),
            Call(virtual_call(FILE_MANAGER, "inferModuleName",
                "(Ljavax/tools/JavaFileManager$Location;)Ljava/lang/String;", linker)?),
            End, ArraySet(self.array), End,
        ]);
        Ok(())
    }

    fn text_index(&self, offset: i32, code: &mut Vec<W<'static>>) {
        code.extend([
            W::LocalGet(Self::TEXTS),
            cast(self.array),
            W::LocalGet(Self::INDEX),
            W::I32Const(3),
            W::I32Mul,
            W::I32Const(offset),
            W::I32Add,
        ]);
    }

    fn diagnostic_source<R: Read + Seek>(
        &self,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<()> {
        code.extend([
            W::LocalGet(Self::SOURCE),
            W::I32Const(-2),
            W::I32Eq,
            W::If(BlockType::Result(PAYLOAD)),
            W::LocalGet(Self::OUTPUTS),
            W::RefAsNonNull,
            W::LocalGet(Self::INDEX),
            W::I32Const(0),
            W::ArrayNewDefault(self.chars),
            W::Call(linker.import(Import::JavaCompilationSourcePath)),
            cast(self.chars),
            W::StructNew(self.string),
        ]);
        manager::path_from_string(linker, code)?;
        code.push(W::LocalSet(Self::FILE_NAME));
        field(self.task, MANAGER, 0, code);
        code.push(W::LocalSet(Self::UNIT));
        forwarding::unwrap_manager(Self::UNIT, linker, code);
        let kind = Builtin::Compiler(JavaFileKind);
        let ty = linker.classes.load_builtin(kind);
        code.push(W::Call(linker.initialize(ty)));
        let source = W::GlobalGet(linker.object_constant(kind, "SOURCE").index);
        manager::managed_path_file(Self::UNIT, Self::FILE_NAME, source, linker, code)?;
        code.push(W::Else);
        code.extend([
            W::LocalGet(Self::SOURCE),
            W::I32Const(0),
            W::I32LtS,
            W::If(BlockType::Result(PAYLOAD)),
            W::RefNull(NULL_REF),
            W::Else,
            W::LocalGet(Self::SOURCE_UNITS),
            cast(self.array),
            W::LocalGet(Self::SOURCE),
            W::ArrayGet(self.array),
            W::End,
            W::End,
        ]);
        Ok(())
    }

    fn report<R: Read + Seek>(
        &self,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<()> {
        let listener = Builtin::Compiler(DiagnosticListener);
        let report = virtual_call(listener, "report", "(Ljavax/tools/Diagnostic;)V", linker)?;
        let diagnostic = linker.builtin_instance(Builtin::Compiler(CompilerDiagnostic));
        let writer = Builtin::Writer(writers::Class::PrintWriter);
        let print_class = linker.builtin_instance(writer);
        let init_writer =
            file_objects::constructor(writer, "(Ljava/io/Writer;Z)V", OBJECT, linker)?;
        let init_stream =
            file_objects::constructor(writer, "(Ljava/io/OutputStream;Z)V", OBJECT, linker)?;
        let println = virtual_call(writer, "println", "(Ljava/lang/String;)V", linker)?;
        let (system, stderr) = linker.standard_error();
        field(self.task, LISTENER, 0, code);
        code.extend([W::RefIsNull, W::If(BlockType::Empty)]);
        field(self.task, WRITER, 0, code);
        code.extend([
            W::LocalTee(Self::UNIT),
            W::RefIsNull,
            W::If(BlockType::Empty),
            W::StructNewDefault(print_class),
            W::LocalTee(Self::STREAM),
            W::Call(system),
            W::GlobalGet(stderr),
            W::I32Const(1),
            W::Call(init_stream),
            W::Else,
            W::StructNewDefault(print_class),
            W::LocalTee(Self::STREAM),
            W::LocalGet(Self::UNIT),
            W::I32Const(1),
            W::Call(init_writer),
            W::End,
            W::LocalGet(Self::STREAM),
            W::LocalGet(Self::MESSAGE),
            W::Call(println),
            W::Else,
        ]);
        code.push(W::Block(BlockType::Empty));
        exceptions::open_catch(code);
        field(self.task, LISTENER, 0, code);
        self.diagnostic_source(linker, code)?;
        code.extend([
            W::LocalGet(Self::MESSAGE),
            W::LocalGet(Self::START),
            W::LocalGet(Self::END),
            W::LocalGet(Self::LINE),
            W::LocalGet(Self::COLUMN),
            W::StructNew(diagnostic),
            W::Call(report),
            W::Br(2),
        ]);
        exceptions::close_catch(code);
        wrap_callback(Self::EXCEPTION, Self::MESSAGE, linker, code)?;
        code.extend([W::End, W::End]);
        Ok(())
    }

    fn outputs<R: Read + Seek>(
        &self,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<()> {
        let location = Builtin::Compiler(StandardLocation);
        let location_class = linker.classes.load_builtin(location);
        let kind = Builtin::Compiler(JavaFileKind);
        let kind_class = linker.classes.load_builtin(kind);
        let output = virtual_call(
            FILE_MANAGER,
            "getJavaFileForOutput",
            FILE_FOR_OUTPUT,
            linker,
        )?;
        let open = virtual_call(FILE, "openOutputStream", "()Ljava/io/OutputStream;", linker)?;
        let delete = virtual_call(FILE, "delete", "()Z", linker)?;
        let write = virtual_call(Builtin::OutputStream, "write", "([B)V", linker)?;
        let close = virtual_call(Builtin::OutputStream, "close", "()V", linker)?;
        let bytes = linker.classes.load("[B")?;
        let next = linker.import(Import::JavaCompilationOutput);
        code.extend([
            W::LocalGet(Self::OUTPUTS),
            W::RefIsNull,
            W::If(BlockType::Empty),
            W::Else,
            W::Call(linker.initialize(location_class)),
            W::Call(linker.initialize(kind_class)),
            W::I32Const(0),
            W::LocalSet(Self::INDEX),
            W::Block(BlockType::Empty),
            W::Loop(BlockType::Empty),
            W::LocalGet(Self::OUTPUTS),
            W::RefAsNonNull,
            W::LocalGet(Self::INDEX),
            W::I32Const(0),
            W::ArrayNewDefault(self.chars),
            W::I32Const(0),
            W::ArrayNewDefault(bytes),
            W::Call(next),
            W::LocalSet(Self::BYTECODE),
            W::LocalSet(Self::MESSAGE),
            W::LocalSet(Self::SOURCE),
            W::LocalGet(Self::BYTECODE),
            W::RefIsNull,
            W::BrIf(1),
        ]);
        field(self.task, MANAGER, 0, code);
        code.extend([
            W::GlobalGet(linker.object_constant(location, "CLASS_OUTPUT").index),
            W::LocalSet(Self::FILE_NAME),
        ]);
        if linker.classes.target_release() >= 11 {
            code.extend([W::LocalGet(Self::SOURCE_MODULES), W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty)]);
            field(self.task, MANAGER, 0, code);
            code.extend([
                W::LocalGet(Self::FILE_NAME),
                W::LocalGet(Self::OUTPUTS), W::RefAsNonNull, W::LocalGet(Self::INDEX),
                W::I32Const(0), W::ArrayNewDefault(self.chars),
                W::Call(linker.import(Import::JavaCompilationOutputModule)),
                cast(self.chars), W::StructNew(self.string),
                W::Call(virtual_call(FILE_MANAGER, "getLocationForModule",
                    "(Ljavax/tools/JavaFileManager$Location;Ljava/lang/String;)Ljavax/tools/JavaFileManager$Location;", linker)?),
                W::LocalSet(Self::FILE_NAME), W::End,
            ]);
        }
        code.extend([
            W::LocalGet(Self::FILE_NAME),
            W::LocalGet(Self::MESSAGE),
            cast(self.chars),
            W::StructNew(self.string),
            W::GlobalGet(linker.object_constant(kind, "CLASS").index),
        ]);
        self.diagnostic_source(linker, code)?;
        code.extend([
            W::Call(output),
            W::LocalTee(Self::UNIT),
            W::Call(open),
            W::LocalSet(Self::STREAM),
        ]);
        self.write_and_close(write, close, delete, code);
        code.extend([W::LocalGet(Self::GENERATED), W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty)]);
        ListBuilder::new(linker)?.append(Self::GENERATED, Self::UNIT, code);
        code.push(W::End);
        code.extend([
            W::LocalGet(Self::INDEX),
            W::I32Const(1),
            W::I32Add,
            W::LocalSet(Self::INDEX),
            W::Br(0),
            W::End,
            W::End,
            W::End,
        ]);
        Ok(())
    }

    fn write_and_close(&self, write: u32, close: u32, delete: u32, code: &mut Vec<W<'static>>) {
        code.push(W::Block(BlockType::Empty));
        exceptions::open_catch(code);
        code.extend([
            W::LocalGet(Self::STREAM),
            W::LocalGet(Self::BYTECODE),
            W::Call(write),
            W::LocalGet(Self::STREAM),
            W::Call(close),
            W::Br(2),
        ]);
        exceptions::close_catch(code);
        code.extend([W::LocalSet(Self::EXCEPTION), W::Block(BlockType::Empty)]);
        exceptions::open_catch(code);
        code.extend([W::LocalGet(Self::STREAM), W::Call(close), W::Br(2)]);
        exceptions::close_catch(code);
        code.extend([W::Drop, W::End, W::Block(BlockType::Empty)]);
        exceptions::open_catch(code);
        code.extend([W::LocalGet(Self::UNIT), W::Call(delete), W::Drop, W::Br(2)]);
        exceptions::close_catch(code);
        code.extend([
            W::Drop,
            W::End,
            W::LocalGet(Self::EXCEPTION),
            W::Throw(exceptions::TAG),
            W::End,
        ]);
    }

    fn failure<R: Read + Seek>(
        &self,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<()> {
        let io = linker.classes.load_builtin(Builtin::IOException);
        code.extend([
            W::LocalTee(Self::EXCEPTION),
            W::RefTestNonNull(HeapType::Concrete(io)),
            W::If(BlockType::Empty),
        ]);
        code.extend([
            W::LocalGet(Self::EXCEPTION),
            W::Call(linker.object_to_string()?),
            W::LocalSet(Self::MESSAGE),
        ]);
        for local in [Self::START, Self::END, Self::LINE, Self::COLUMN] {
            code.extend([W::I64Const(-1), W::LocalSet(local)]);
        }
        code.extend([W::Else, W::LocalGet(Self::EXCEPTION)]);
        wrap_callback(Self::EXCEPTION, Self::MESSAGE, linker, code)?;
        code.push(W::End);
        Ok(())
    }

    fn flush<R: Read + Seek>(
        &self,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<()> {
        let flush = virtual_call(FILE_MANAGER, "flush", "()V", linker)?;
        field(self.task, MANAGER, 0, code);
        code.extend([W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty)]);
        field(self.task, MANAGER, 0, code);
        code.extend([W::Call(flush), W::End]);
        Ok(())
    }
}

fn wrap_callback<R: Read + Seek>(
    error: u32,
    message: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.extend([
        W::LocalTee(error),
        W::Call(linker.object_to_string()?),
        W::LocalSet(message),
    ]);
    code.extend(exceptions::new_throwable(
        linker.exception(Builtin::RuntimeException),
        W::LocalGet(error),
        W::LocalGet(message),
        true,
    ));
    code.push(W::Throw(exceptions::TAG));
    Ok(())
}

// Preserve element identity for the lifetime of a task. The source snapshots
// use the same file-manager callbacks as CompilationTask.call().
fn analyze<R: Read + Seek>(
    roots: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    use crate::java::compiler::emit::processing;
    let task = linker.classes.load_builtin(Builtin::Compiler(TaskImpl));
    let model = linker.classes.load_compiler_model()?;
    let raw = linker.classes.load("[Ljava/lang/Object;")?;
    let compiler = Call {
        task, array: raw, chars: linker.classes.load("[C")?, string: linker.runtime_string(),
    };
    check_unused(TaskImpl, false, linker, code);
    field(task, MODEL, 0, code);
    code.extend([W::RefIsNull, W::If(BlockType::Empty)]);
    compiler.sources(linker, code)?;
    field(task, MANAGER, 0, code);
    code.push(W::LocalSet(Call::UNIT));
    forwarding::unwrap_manager(Call::UNIT, linker, code);
    let standard = linker.classes.load_builtin(Builtin::Compiler(JavacFileManager));
    code.extend([W::LocalGet(Call::UNIT), W::RefTestNonNull(HeapType::Concrete(standard)), W::If(BlockType::Empty)]);
    manager::task_locations(Call::UNIT, Call::MESSAGE, compiler.array, compiler.string, compiler.chars, linker, code)?;
    code.extend([W::Drop, W::LocalSet(Call::PATCH_PATHS), W::LocalSet(Call::MODULE_PATHS), W::LocalSet(Call::LOCATION_PATHS), W::End]);
    field(task, OPTIONS, 0, code);
    code.extend([
        cast(compiler.array), W::LocalGet(Call::TEXTS), cast(compiler.array),
        W::I32Const(i32::from(linker.classes.target_release())),
        W::I32Const(0), W::ArrayNewDefault(compiler.chars),
    ]);
    for slot in [Call::LOCATION_PATHS, Call::MODULE_PATHS, Call::PATCH_PATHS] {
        code.extend([W::LocalGet(slot), W::RefCastNullable(HeapType::Concrete(compiler.array))]);
    }
    code.extend([
        W::Call(linker.import(Import::AnalyzeJavaTask)),
        W::StructNew(compiler.string), W::LocalSet(Call::MESSAGE),
        W::If(BlockType::Empty),
    ]);
    exceptions::throw_new_with_message(linker.exception(Builtin::IllegalStateException), W::LocalGet(Call::MESSAGE), code);
    let factory = linker.call(model, &crate::java::classfile::MethodRef {
        class: processing::MODEL.into(), name: "forTask".into(),
        descriptor: "(Ljava/lang/String;Z)LUnjwProcessorModel;".into(),
    }, false)?;
    code.extend([
        W::End, W::LocalGet(0), cast(task), W::Call(linker.initialize(model)),
        W::LocalGet(Call::MESSAGE), W::I32Const(i32::from(linker.classes.target_release() >= 9)),
        W::Call(factory), W::StructSet { struct_type_index: task, field_index: MODEL },
        W::LocalGet(0), cast(task), W::LocalGet(Call::TEXTS),
        W::StructSet { struct_type_index: task, field_index: SNAPSHOT }, W::End,
    ]);
    field(task, MODEL, 0, code);
    if roots {
        code.push(W::Call(linker.virtual_call(model, &crate::java::classfile::MethodRef {
            class: processing::MODEL.into(), name: "roots".into(),
            descriptor: "()Ljava/util/Set;".into(),
        }, false)?.0));
    }
    Ok(Call::locals())
}

fn call_task<R: Read + Seek>(
    generate: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let task = linker.classes.load_builtin(Builtin::Compiler(TaskImpl));
    linker.classes.load("[Ljava/lang/Object;")?;
    let compiler = Call {
        task,
        array: linker
            .classes
            .reference_array()
            .context("Java compiler source arrays")?,
        chars: linker.classes.load("[C")?,
        string: linker.runtime_string(),
    };
    check_unused(TaskImpl, true, linker, code);
    if generate {
        ListBuilder::new(linker)?.allocate(Call::GENERATED, code);
    }
    field(task, OPTIONS, 0, code);
    code.extend([
        cast(compiler.array),
        W::I32Const(i32::from(linker.classes.target_release())),
        W::I32Const(0),
        W::ArrayNewDefault(compiler.chars),
        W::Call(linker.import(Import::JavaCompilationLevelError)),
        W::LocalTee(Call::MESSAGE),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(Call::MESSAGE),
        cast(compiler.chars),
        W::StructNew(compiler.string),
        W::LocalSet(Call::MESSAGE),
    ]);
    exceptions::throw_new_with_message(
        linker.exception(Builtin::IllegalStateException),
        W::LocalGet(Call::MESSAGE),
        code,
    );
    code.push(W::End);
    if linker.classes.target_release() >= 11 {
        selected::expand(&compiler, linker, code)?;
        field(task, UNITS, 0, code);
        code.extend([
            cast(compiler.array),
            W::ArrayLen,
            W::I32Eqz,
            W::If(BlockType::Empty),
        ]);
        let message = concat::word("error: no source files", linker);
        exceptions::throw_new_with_message(
            linker.exception(Builtin::IllegalStateException),
            W::Call(message),
            code,
        );
        code.push(W::End);
    }
    code.extend([
        W::I32Const(-1),
        W::LocalSet(Call::SOURCE),
        W::Block(BlockType::Empty),
    ]);
    exceptions::open_catch(code);
    if linker.classes.target_release() >= 11 {
        let location = Builtin::Compiler(StandardLocation);
        let ty = linker.classes.load_builtin(location);
        code.push(W::Call(linker.initialize(ty)));
        field(task, MANAGER, 0, code);
        code.extend([
            W::GlobalGet(linker.object_constant(location, "MODULE_SOURCE_PATH").index),
            W::Call(virtual_call(FILE_MANAGER, "hasLocation", "(Ljavax/tools/JavaFileManager$Location;)Z", linker)?),
            W::If(BlockType::Empty),
        ]);
        field(task, UNITS, 0, code);
        code.extend([cast(compiler.array), W::ArrayLen, W::ArrayNewDefault(compiler.array),
            W::LocalSet(Call::SOURCE_MODULES), W::End]);
    }
    // Reuse the text seen by analyze(), including for one-shot file objects.
    // Module selection can expand the input set, requiring a fresh read.
    field(task, SNAPSHOT, 0, code);
    code.extend([
        W::LocalTee(Call::TEXTS), W::RefIsNull,
        W::LocalGet(Call::SOURCE_MODULES), W::RefIsNull, W::I32Eqz, W::I32Or,
        W::If(BlockType::Empty),
    ]);
    compiler.sources(linker, code)?;
    code.push(W::Else);
    field(task, UNITS, 0, code);
    code.extend([W::LocalSet(Call::SOURCE_UNITS), W::End]);
    let standard_manager = linker
        .classes
        .load_builtin(Builtin::Compiler(JavacFileManager));
    field(task, MANAGER, 0, code);
    code.push(W::LocalSet(Call::UNIT));
    forwarding::unwrap_manager(Call::UNIT, linker, code);
    code.extend([
        W::LocalGet(Call::UNIT),
        W::RefTestNonNull(HeapType::Concrete(standard_manager)),
        W::If(BlockType::Empty),
    ]);
    field(standard_manager, manager::MODULES, Call::UNIT, code);
    code.push(W::LocalSet(Call::SOURCE_TABLE));
    field(standard_manager, manager::CHARSET, Call::UNIT, code);
    let charset = Builtin::Document(crate::wasm::bytecode::documents::Class::Charset);
    code.extend([
        W::LocalTee(Call::MESSAGE),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(Call::MESSAGE),
        W::Call(virtual_call(charset, "name", STR, linker)?),
        W::LocalSet(Call::MESSAGE),
    ]);
    code.extend(standard::text(Call::MESSAGE, compiler.string, compiler.chars));
    code.extend([W::LocalSet(Call::ENCODING), W::End]);
    manager::task_locations(
        Call::UNIT,
        Call::MESSAGE,
        compiler.array,
        compiler.string,
        compiler.chars,
        linker,
        code,
    )?;
    code.extend([
        W::LocalSet(Call::DESTINATION),
        W::LocalSet(Call::PATCH_PATHS),
        W::LocalSet(Call::MODULE_PATHS),
        W::LocalSet(Call::LOCATION_PATHS),
        W::End,
    ]);
    field(task, MANAGER, 0, code);
    code.push(W::LocalSet(Call::UNIT));
    field(task, OPTIONS, 0, code);
    code.extend([
        cast(compiler.array),
        W::LocalGet(Call::TEXTS),
        cast(compiler.array),
        W::I32Const(i32::from(linker.classes.target_release())),
    ]);
    code.extend([
        W::LocalGet(Call::UNIT),
        W::RefIsNull,
        W::I32Eqz,
        W::LocalGet(Call::UNIT),
        W::RefTestNonNull(HeapType::Concrete(standard_manager)),
        W::I32Eqz,
        W::I32And,
        W::I32Const(i32::from(generate)),
        W::I32Or,
        W::I32Const(0),
        W::ArrayNewDefault(compiler.chars),
        W::LocalGet(Call::LOCATION_PATHS),
        W::RefCastNullable(HeapType::Concrete(compiler.array)),
        W::LocalGet(Call::DESTINATION),
        W::RefCastNullable(HeapType::Concrete(compiler.chars)),
        W::LocalGet(Call::MODULE_PATHS),
        W::RefCastNullable(HeapType::Concrete(compiler.array)),
        W::LocalGet(Call::PATCH_PATHS),
        W::RefCastNullable(HeapType::Concrete(compiler.array)),
        W::LocalGet(Call::SOURCE_MODULES),
        W::RefCastNullable(HeapType::Concrete(compiler.array)),
        W::LocalGet(Call::SOURCE_TABLE),
        W::LocalGet(Call::ENCODING),
        W::RefCastNullable(HeapType::Concrete(compiler.chars)),
        W::Call(linker.import(Import::CompileJavaTaskWithEncoding)),
        W::LocalSet(Call::OUTPUTS),
        W::LocalSet(Call::MESSAGE),
        W::LocalSet(Call::COLUMN),
        W::LocalSet(Call::LINE),
        W::LocalSet(Call::END),
        W::LocalSet(Call::START),
        W::LocalSet(Call::SOURCE),
        W::LocalGet(Call::MESSAGE),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    compiler.outputs(linker, code)?;
    code.extend([
        W::Else,
        W::LocalGet(Call::MESSAGE),
        cast(compiler.chars),
        W::StructNew(compiler.string),
        W::LocalSet(Call::MESSAGE),
        W::End,
        W::Br(2),
    ]);
    exceptions::close_catch(code);
    compiler.failure(linker, code)?;
    code.extend([
        W::End,
        W::LocalGet(Call::MESSAGE),
        W::RefIsNull,
        W::If(BlockType::Result(ValType::I32)),
        W::I32Const(1),
        W::Else,
    ]);
    compiler.report(linker, code)?;
    code.extend([W::I32Const(0), W::End]);
    compiler.flush(linker, code)?;
    if generate {
        code.extend([W::Drop, W::LocalGet(Call::GENERATED)]);
    } else {
        code.push(W::Call(linker.wrapper_factory(Primitive::Boolean)));
    }
    Ok(Call::locals())
}

// Known names preserve enum identity. Other names are interned in a
// deployment-local map independently of the lifetime of each file manager.
fn location_for<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    use W::*;
    let standard = Builtin::Compiler(StandardLocation);
    let owner = linker.classes.load_builtin(standard);
    code.push(Call(linker.initialize(owner)));
    nonnull(0, linker, code);
    let eq = linker.string_equals();
    for &name in locations(linker.classes.target_release()) {
        code.extend([
            LocalGet(0),
            Call(concat::word(name, linker)),
            Call(eq),
            If(BlockType::Empty),
            GlobalGet(linker.object_constant(standard, name).index),
            Return,
            End,
        ]);
    }
    let map = Builtin::Collections(collections::Class::HashMap);
    let ty = linker.builtin_instance(map);
    let init = file_objects::constructor(map, "()V", OBJECT, linker)?;
    let cache = linker.builtin_global(
        "javax/tools/StandardLocation/namedLocations",
        crate::wasm::bytecode::Value::Ref(ty),
    );
    let location = linker.builtin_instance(Builtin::Compiler(NamedLocation));
    code.extend([
        GlobalGet(cache),
        RefIsNull,
        If(BlockType::Empty),
        StructNewDefault(ty),
        LocalTee(1),
        Call(init),
        LocalGet(1),
        GlobalSet(cache),
        End,
        GlobalGet(cache),
        LocalGet(0),
        Call(virtual_call(
            map,
            "get",
            "(Ljava/lang/Object;)Ljava/lang/Object;",
            linker,
        )?),
        LocalTee(1),
        RefIsNull,
        If(BlockType::Empty),
        GlobalGet(cache),
        LocalGet(0),
        LocalGet(0),
        StructNew(location),
        LocalTee(1),
        Call(virtual_call(
            map,
            "put",
            "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
            linker,
        )?),
        Drop,
        End,
        LocalGet(1),
    ]);
    Ok(vec![PAYLOAD])
}

fn document<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    check_unused(JavadocTask, true, linker, code);
    let task = linker.classes.load_builtin(Builtin::Compiler(JavadocTask));
    linker.classes.load("[Ljava/lang/Object;")?;
    let model = Call {
        task,
        array: linker
            .classes
            .reference_array()
            .context("documentation inputs")?,
        chars: linker.classes.load("[C")?,
        string: linker.runtime_string(),
    };
    model.sources(linker, code)?;
    field(task, OPTIONS, 0, code);
    code.extend([
        cast(model.array),
        W::LocalGet(Call::TEXTS),
        cast(model.array),
        W::I32Const(i32::from(linker.classes.target_release())),
        W::Call(linker.import(Import::JavadocTask)),
        W::Call(linker.wrapper_factory(Primitive::Boolean)),
    ]);
    Ok(Call::locals())
}
