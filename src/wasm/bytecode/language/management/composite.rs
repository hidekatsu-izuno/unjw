//! Structural conversion of JMX management snapshots.
use super::*;
use crate::wasm::bytecode::{
    boxing::Primitive, documents::nonnull, exceptions, instant::static_call,
};
use jmx::openmbean::Class::{CompositeData, CompositeType};

pub(super) const DATA: Builtin = jmx::builtin(jmx::Class::Open(CompositeData));
pub(super) const TYPE: Builtin = jmx::builtin(jmx::Class::Open(CompositeType));
const SAMPLES: [&str; 4] = ["init", "used", "committed", "max"];
pub(super) const SCHEMA: u32 = 1;
pub(super) const TEMP: u32 = 2;

pub(super) fn reject_if<R: Read + Seek>(
    exception: Builtin,
    message: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.push(W::If(BlockType::Empty));
    exceptions::throw_new_with_message(
        linker.exception(exception),
        W::Call(word(message, linker)),
        code,
    );
    code.push(W::End);
}

// The source may add attributes and choose its own type name. Validate
// every required OpenType before calling any user-supplied value getters.
fn validate<R: Read + Seek>(
    kind: Class,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let error = match kind {
        MemoryNotificationInfo => "Unexpected composite type for MemoryNotificationInfo",
        MemoryUsage => "Unexpected composite type for MemoryUsage",
        MonitorInfo => "Unexpected composite type for MonitorInfo",
        LockInfo => "Unexpected composite type for LockInfo",
        _ => unreachable!(),
    };
    let get_type = virtual_call(
        TYPE,
        "getType",
        "(Ljava/lang/String;)Ljavax/management/openmbean/OpenType;",
        linker,
    )?;
    let equals = virtual_call(jmx::SIMPLE_TYPE, "equals", "(Ljava/lang/Object;)Z", linker)?;
    let require = |key: &str, kind: &str, linker: &mut Linker<R>, code: &mut Vec<W<'static>>| {
        let slot = linker.object_constant(jmx::SIMPLE_TYPE, kind);
        code.extend([
            W::Call(linker.initialize(slot.owner)),
            W::GlobalGet(slot.index),
            W::LocalGet(SCHEMA),
            W::Call(word(key, linker)),
            W::Call(get_type),
            W::Call(equals),
            W::I32Eqz,
        ]);
        reject_if(Builtin::IllegalArgumentException, error, linker, code);
    };
    code.extend([
        W::LocalGet(0),
        W::Call(virtual_call(
            DATA,
            "getCompositeType",
            "()Ljavax/management/openmbean/CompositeType;",
            linker,
        )?),
        W::LocalTee(SCHEMA),
        W::RefIsNull,
    ]);
    reject_if(Builtin::IllegalArgumentException, error, linker, code);
    if matches!(kind, LockInfo | MonitorInfo) {
        require("className", "STRING", linker, code);
        require("identityHashCode", "INTEGER", linker, code);
        if kind == LockInfo {
            return Ok(());
        }
        require("lockedStackDepth", "INTEGER", linker, code);
    }
    if matches!(kind, MemoryNotificationInfo | MonitorInfo) {
        let nested = if kind == MonitorInfo {
            "lockedStackFrame"
        } else {
            require("count", "LONG", linker, code);
            require("poolName", "STRING", linker, code);
            "usage"
        };
        code.extend([
            W::LocalGet(SCHEMA),
            W::Call(word(nested, linker)),
            W::Call(get_type),
            W::LocalTee(SCHEMA),
            W::RefTestNonNull(HeapType::Concrete(linker.classes.load_builtin(TYPE))),
            W::I32Eqz,
        ]);
        reject_if(Builtin::IllegalArgumentException, error, linker, code);
    }
    if kind == MonitorInfo {
        for key in ["className", "methodName", "fileName"] {
            require(key, "STRING", linker, code);
        }
        require("lineNumber", "INTEGER", linker, code);
        require("nativeMethod", "BOOLEAN", linker, code);
    } else {
        for key in SAMPLES {
            require(key, "LONG", linker, code);
        }
    }
    Ok(())
}

fn constructor<R: Read + Seek>(
    caller: u32,
    target: Builtin,
    descriptor: &str,
    linker: &mut Linker<R>,
) -> Result<u32> {
    let class = linker.builtin_instance(target);
    linker
        .construct(
            caller,
            &reference(target, "<init>", descriptor),
            class,
            class,
        )?
        .context("missing management value constructor")
}

pub(super) fn read<R: Read + Seek>(
    class: u32,
    kind: Class,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    code.extend([
        W::LocalGet(0),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::RefNull(NULL_REF),
        W::Return,
        W::End,
    ]);
    if kind == ThreadInfo {
        return thread_info::restore::read(class, linker, code);
    }
    validate(kind, linker, code)?;
    let get = virtual_call(
        DATA,
        "get",
        "(Ljava/lang/String;)Ljava/lang/Object;",
        linker,
    )?;
    let value = |key: &str, ty, linker: &mut Linker<R>, code: &mut Vec<W<'static>>| {
        code.extend([W::LocalGet(0), W::Call(word(key, linker)), W::Call(get)]);
        let target = linker.classes.load_builtin(ty);
        linker.checked_cast(target, TEMP, code);
    };
    let owner = Builtin::Language(LanguageClass::Management(kind));
    let result = linker.builtin_instance(owner);
    if matches!(kind, LockInfo | MonitorInfo) {
        let int = Builtin::Wrapper(Primitive::Int);
        let unbox = virtual_call(int, "intValue", "()I", linker)?;
        code.extend([W::StructNewDefault(result), W::LocalTee(3)]);
        value("className", Builtin::String, linker, code);
        value("identityHashCode", int, linker, code);
        nonnull(TEMP, linker, code);
        code.push(W::Call(unbox));
        let descriptor = if kind == MonitorInfo {
            value("lockedStackDepth", int, linker, code);
            nonnull(TEMP, linker, code);
            code.push(W::Call(unbox));
            value("lockedStackFrame", DATA, linker, code);
            // No more attributes of the enclosing monitor are needed.
            code.extend([
                W::LocalTee(0),
                W::RefIsNull,
                W::If(BlockType::Result(PAYLOAD)),
                W::RefNull(NULL_REF),
                W::Else,
            ]);
            frame(class, get, unbox, linker, code)?;
            code.push(W::End);
            "(Ljava/lang/String;IILjava/lang/StackTraceElement;)V"
        } else {
            "(Ljava/lang/String;I)V"
        };
        code.extend([
            W::Call(constructor(class, owner, descriptor, linker)?),
            W::LocalGet(3),
        ]);
        return Ok(vec![PAYLOAD; if kind == MonitorInfo { 4 } else { 3 }]);
    }
    let long = Builtin::Wrapper(Primitive::Long);
    let unbox = virtual_call(long, "longValue", "()J", linker)?;
    if kind == MemoryNotificationInfo {
        value("poolName", Builtin::String, linker, code);
        code.extend([W::LocalGet(TEMP), W::RefIsNull]);
        reject_if(
            Builtin::IllegalArgumentException,
            "Invalid composite data: Attribute poolName has null value",
            linker,
            code,
        );
        value("usage", DATA, linker, code);
        code.push(W::Call(static_call(
            class,
            Builtin::Language(LanguageClass::Management(MemoryUsage)),
            "from",
            "(Ljavax/management/openmbean/CompositeData;)Ljava/lang/management/MemoryUsage;",
            linker,
        )?));
    }
    let keys: &[&str] = if kind == MemoryNotificationInfo {
        &["count"]
    } else {
        &SAMPLES
    };
    for &key in keys {
        value(key, long, linker, code);
        if kind == MemoryUsage {
            // CompositeDataSupport permits null even for SimpleType.LONG.
            code.extend([W::LocalGet(TEMP), W::RefIsNull]);
            reject_if(
                Builtin::IllegalArgumentException,
                &format!("Invalid composite data: Attribute {key} has null value"),
                linker,
                code,
            );
        } else {
            nonnull(TEMP, linker, code);
        }
        code.push(W::Call(unbox));
    }
    // OpenJDK's composite constructors do not repeat the public constructor's
    // range checks and allow a null nested usage.
    code.push(W::StructNew(result));
    Ok(vec![PAYLOAD; 2])
}

// Java 9+ reads module attributes only for the exact platform schema.
// The older five attributes remain sufficient for other compatible types.
pub(super) fn frame<R: Read + Seek>(
    caller: u32,
    get: u32,
    unbox: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    const FRAME: Builtin = Builtin::StackTraceElement;
    const MODULE_KEYS: [&str; 3] = ["classLoaderName", "moduleName", "moduleVersion"];
    let frame = linker.builtin_instance(FRAME);
    let text = linker.runtime_string();
    let modules = linker.classes.target_release() >= 9;
    code.extend([W::StructNewDefault(frame), W::LocalSet(4)]);
    if modules {
        let set = Builtin::Collections(collections::Class::Set);
        let string = linker.object_constant(jmx::SIMPLE_TYPE, "STRING");
        let get_type = virtual_call(
            TYPE,
            "getType",
            "(Ljava/lang/String;)Ljavax/management/openmbean/OpenType;",
            linker,
        )?;
        let equals = virtual_call(jmx::SIMPLE_TYPE, "equals", "(Ljava/lang/Object;)Z", linker)?;
        code.extend([
            W::LocalGet(0),
            W::Call(virtual_call(
                DATA,
                "getCompositeType",
                "()Ljavax/management/openmbean/CompositeType;",
                linker,
            )?),
            W::LocalTee(SCHEMA),
            W::Call(virtual_call(jmx::OPEN_TYPE, "getTypeName", STRING, linker)?),
            W::Call(word("java.lang.StackTraceElement", linker)),
            W::Call(linker.string_equals()),
            W::LocalGet(SCHEMA),
            W::Call(virtual_call(TYPE, "keySet", "()Ljava/util/Set;", linker)?),
            W::Call(virtual_call(set, "size", "()I", linker)?),
            W::I32Const(8),
            W::I32Eq,
            W::I32And,
        ]);
        for key in MODULE_KEYS {
            code.extend([
                W::GlobalGet(string.index),
                W::LocalGet(SCHEMA),
                W::Call(word(key, linker)),
                W::Call(get_type),
                W::Call(equals),
                W::I32And,
            ]);
        }
        code.push(W::If(BlockType::Empty));
    }
    for full in [true, false] {
        if full && !modules {
            continue;
        }
        code.push(W::LocalGet(4));
        for key in
            MODULE_KEYS
                .into_iter()
                .filter(|_| full)
                .chain(["className", "methodName", "fileName"])
        {
            code.extend([W::LocalGet(0), W::Call(word(key, linker)), W::Call(get)]);
            linker.checked_cast(text, TEMP, code);
        }
        code.extend([
            W::LocalGet(0),
            W::Call(word("lineNumber", linker)),
            W::Call(get),
        ]);
        let int = linker
            .classes
            .load_builtin(Builtin::Wrapper(Primitive::Int));
        linker.checked_cast(int, TEMP, code);
        nonnull(TEMP, linker, code);
        let descriptor = if full {
            "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;I)V"
        } else {
            "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;I)V"
        };
        code.extend([
            W::Call(unbox),
            W::Call(constructor(caller, FRAME, descriptor, linker)?),
        ]);
        if full {
            code.push(W::Else);
        }
    }
    if modules {
        code.push(W::End);
    }
    code.push(W::LocalGet(4));
    Ok(())
}
