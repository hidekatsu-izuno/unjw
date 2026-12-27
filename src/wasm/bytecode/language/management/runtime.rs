//! RuntimeMXBean values for the running Java deployment.

use super::*;
use crate::wasm::bytecode::{Value, exceptions};

const CONTRACT: &str = "()Ljava/lang/management/RuntimeMXBean;";
const MAP: &str = "()Ljava/util/Map;";
const BEAN: Builtin = Builtin::Language(LanguageClass::Management(Class::RuntimeBean));
const ARRAYS: Builtin = Builtin::Streams(crate::wasm::bytecode::streams::Class::Arrays);
const COLLECTIONS: Builtin = Builtin::Collections(collections::Class::Collections);
const HASH_MAP: Builtin = Builtin::Collections(collections::Class::HashMap);
const PROPERTIES: Builtin = Builtin::Collections(collections::Class::Properties);
const SET: Builtin = Builtin::Collections(collections::Class::Set);
const ITERATOR: Builtin = Builtin::Collections(collections::Class::Iterator);

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Factory,
    Abstract,
    Name,
    Property(&'static str),
    Metric(i32),
    ManagementVersion,
    BootPathSupported,
    BootPath,
    InputArguments,
    SystemProperties,
    ObjectName,
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (Factory, "getRuntimeMXBean", CONTRACT) => Self::Factory,
        (RuntimeContract | RuntimeBean, "getPid", "()J") => Self::Metric(metrics::RUNTIME_PID),
        (RuntimeContract, "getName" | "getVmName" | "getVmVendor" | "getVmVersion" | "getSpecName"
            | "getSpecVendor" | "getSpecVersion" | "getManagementSpecVersion" | "getClassPath"
            | "getLibraryPath" | "getBootClassPath", STRING) => Self::Abstract,
        (RuntimeContract, "isBootClassPathSupported", "()Z") => Self::Abstract,
        (RuntimeContract, "getInputArguments", BEANS) => Self::Abstract,
        (RuntimeContract, "getUptime" | "getStartTime", "()J") => Self::Abstract,
        (RuntimeContract, "getSystemProperties", MAP) => Self::Abstract,
        (RuntimeBean, "getName", STRING) => Self::Name,
        (RuntimeBean, "getVmName", STRING) => Self::Property("java.vm.name"),
        (RuntimeBean, "getVmVendor", STRING) => Self::Property("java.vm.vendor"),
        (RuntimeBean, "getVmVersion", STRING) => Self::Property("java.vm.version"),
        (RuntimeBean, "getSpecName", STRING) => Self::Property("java.vm.specification.name"),
        (RuntimeBean, "getSpecVendor", STRING) => Self::Property("java.vm.specification.vendor"),
        (RuntimeBean, "getSpecVersion", STRING) => Self::Property("java.vm.specification.version"),
        (RuntimeBean, "getClassPath", STRING) => Self::Property("java.class.path"),
        (RuntimeBean, "getLibraryPath", STRING) => Self::Property("java.library.path"),
        (RuntimeBean, "getManagementSpecVersion", STRING) => Self::ManagementVersion,
        (RuntimeBean, "isBootClassPathSupported", "()Z") => Self::BootPathSupported,
        (RuntimeBean, "getBootClassPath", STRING) => Self::BootPath,
        (RuntimeBean, "getInputArguments", BEANS) => Self::InputArguments,
        (RuntimeBean, "getUptime", "()J") => Self::Metric(metrics::RUNTIME_UPTIME),
        (RuntimeBean, "getStartTime", "()J") => Self::Metric(metrics::RUNTIME_START_TIME),
        (RuntimeBean, "getSystemProperties", MAP) => Self::SystemProperties,
        (RuntimeBean, "getObjectName", OBJECT_NAME) => Self::ObjectName,
    }

    pub(super) fn since(self) -> u16 {
        if matches!(self, Self::Metric(metrics::RUNTIME_PID)) {
            10
        } else {
            8
        }
    }

    pub(super) fn flags(self) -> u16 {
        PUBLIC
            | match self {
                Self::Factory => STATIC,
                Self::Abstract => ABSTRACT,
                _ => 0,
            }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        let release = linker.classes.target_release();
        match self {
            Self::Factory => {
                let cache = linker.object_constant(FACTORY, "runtime").index;
                code.extend([
                    W::GlobalGet(cache),
                    W::RefIsNull,
                    W::If(BlockType::Empty),
                    W::StructNewDefault(linker.builtin_instance(BEAN)),
                    W::GlobalSet(cache),
                    W::End,
                    W::GlobalGet(cache),
                ]);
            }
            Self::Abstract => code.push(W::Unreachable),
            Self::Name => {
                let chars = linker.classes.load("[C")?;
                code.extend([
                    W::I32Const(0),
                    W::ArrayNewDefault(chars),
                    W::Call(linker.import(Import::RuntimeManagementName)),
                    W::RefCastNonNull(HeapType::Concrete(chars)),
                    W::StructNew(linker.runtime_string()),
                ]);
            }
            Self::Property(name) => {
                let get = reference(
                    Builtin::System,
                    "getProperty",
                    "(Ljava/lang/String;)Ljava/lang/String;",
                );
                code.extend([
                    W::Call(word(name, linker)),
                    W::Call(linker.call(class, &get, false)?),
                ]);
            }
            Self::Metric(kind) => measure(Import::RuntimeManagementMetric, kind, linker, code),
            Self::ManagementVersion => {
                let version = match release {
                    8 => "1.2",
                    11 => "2.0",
                    17 => "3.0",
                    _ => "4.0",
                };
                code.push(W::Call(word(version, linker)));
            }
            Self::BootPathSupported => code.push(W::I32Const(i32::from(release == 8))),
            Self::BootPath if release == 8 => {
                let get = reference(
                    Builtin::System,
                    "getProperty",
                    "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",
                );
                code.extend([
                    W::Call(word("sun.boot.class.path", linker)),
                    W::Call(word("", linker)),
                    W::Call(linker.call(class, &get, false)?),
                ]);
            }
            Self::BootPath => {
                let message = W::Call(word("Boot class path mechanism is not supported", linker));
                exceptions::throw_new_with_message(
                    linker.exception(Builtin::UnsupportedOperationException),
                    message,
                    code,
                );
            }
            Self::InputArguments => input_arguments(class, linker, code)?,
            Self::SystemProperties => return system_properties(class, linker, code),
            Self::ObjectName => object_name::known("java.lang:type=Runtime", linker, code)?,
        }
        Ok(Vec::new())
    }
}

fn input_arguments<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let strings = linker.classes.load("[Ljava/lang/String;")?;
    let chars = linker.classes.load("[C")?;
    let list = linker
        .classes
        .load_builtin(Builtin::Collections(collections::Class::List));
    let cache = linker.builtin_global(
        "java/lang/management/RuntimeMXBean/inputArguments",
        Value::Ref(list),
    );
    let as_list = reference(ARRAYS, "asList", "([Ljava/lang/Object;)Ljava/util/List;");
    let immutable = reference(
        COLLECTIONS,
        "unmodifiableList",
        "(Ljava/util/List;)Ljava/util/List;",
    );
    code.extend([
        W::GlobalGet(cache),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::ArrayNewDefault(strings),
        W::I32Const(0),
        W::ArrayNewDefault(chars),
        W::Call(word("", linker)),
        W::RefCastNonNull(HeapType::Concrete(linker.runtime_string())),
        W::Call(linker.import(Import::RuntimeInputArguments)),
        W::Call(linker.call(class, &as_list, false)?),
        W::Call(linker.call(class, &immutable, false)?),
        W::GlobalSet(cache),
        W::End,
        W::GlobalGet(cache),
    ]);
    Ok(())
}

fn system_properties<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const PROPS: u32 = 1;
    const KEYS: u32 = 2;
    const OUTPUT: u32 = 3;
    const KEY: u32 = 4;
    let map = linker.builtin_instance(HASH_MAP);
    let constructor = reference(HASH_MAP, "<init>", "()V");
    let empty = linker
        .construct(class, &constructor, map, map)?
        .expect("HashMap constructor");
    let props = reference(Builtin::System, "getProperties", "()Ljava/util/Properties;");
    code.extend([
        W::Call(linker.call(class, &props, false)?),
        W::LocalTee(PROPS),
        W::Call(virtual_call(
            PROPERTIES,
            "stringPropertyNames",
            "()Ljava/util/Set;",
            linker,
        )?),
        W::Call(virtual_call(
            SET,
            "iterator",
            "()Ljava/util/Iterator;",
            linker,
        )?),
        W::LocalSet(KEYS),
        W::StructNewDefault(map),
        W::LocalTee(OUTPUT),
        W::Call(empty),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(KEYS),
        W::Call(virtual_call(ITERATOR, "hasNext", "()Z", linker)?),
        W::I32Eqz,
        W::BrIf(1),
        W::LocalGet(OUTPUT),
        W::LocalGet(KEYS),
        W::Call(virtual_call(
            ITERATOR,
            "next",
            "()Ljava/lang/Object;",
            linker,
        )?),
        W::LocalTee(KEY),
        W::LocalGet(PROPS),
        W::LocalGet(KEY),
        W::Call(virtual_call(
            PROPERTIES,
            "getProperty",
            "(Ljava/lang/String;)Ljava/lang/String;",
            linker,
        )?),
        W::Call(virtual_call(
            HASH_MAP,
            "put",
            "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
            linker,
        )?),
        W::Drop,
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(OUTPUT),
    ]);
    Ok(vec![PAYLOAD; 4])
}
