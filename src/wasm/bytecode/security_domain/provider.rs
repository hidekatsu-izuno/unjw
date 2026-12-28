//! Provider identity and the Properties backing store shared with security engines.

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, HeapType, Instruction as W, ValType};

use crate::java::classfile::{MethodRef, PROTECTED, PUBLIC, SYNCHRONIZED};
use crate::wasm::bytecode::{
    boxing::Primitive,
    collections::{self, Class as Collection},
    concat::{object_string, word},
    documents::{field, virtual_call},
    exceptions::{self, Builtin, PAYLOAD, TAG},
    instant::static_call,
    link::{Linker, NULL_REF},
};

use super::{Class, permission};

pub(super) const FIELDS: &[ValType] = &[
    PAYLOAD,
    ValType::F64,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
];
const PROPERTIES: Builtin = Builtin::Collections(Collection::Properties);
const PUT: &str = "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;";
const REMOVE: &str = "(Ljava/lang/Object;)Ljava/lang/Object;";
const STRING: &str = "()Ljava/lang/String;";

pub(super) struct Layout {
    name: u32,
    version: u32,
    text: u32,
    info: u32,
    pub(super) services: u32,
    pub(super) snapshot: u32,
    pub(super) legacy: u32,
    pub(super) aliases: u32,
}

impl Layout {
    pub(super) fn new() -> Self {
        let offset =
            (Collection::Hashtable.fields().len() + Collection::Properties.fields().len()) as u32;
        Self {
            name: offset,
            version: offset + 1,
            text: offset + 2,
            info: offset + 3,
            services: offset + 4,
            snapshot: offset + 5,
            legacy: offset + 6,
            aliases: offset + 7,
        }
    }
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Construct(bool),
    Name,
    Version,
    VersionText,
    Info,
    Describe,
    Configured,
    Configure,
    Mutate(&'static str, &'static str, u32, bool),
    Forward(&'static str, &'static str, u32),
    Bulk(bool),
    Clear,
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, _name, _descriptor => Self;
        (Class::Provider | Class::AuthProvider, "<init>", "(Ljava/lang/String;DLjava/lang/String;)V") => Self::Construct(false),
        (Class::Provider | Class::AuthProvider, "<init>", "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V") => Self::Construct(true),
        (Class::Provider, "getName", STRING) => Self::Name,
        (Class::Provider, "getVersion", "()D") => Self::Version,
        (Class::Provider, "getVersionStr", STRING) => Self::VersionText,
        (Class::Provider, "getInfo", STRING) => Self::Info,
        (Class::Provider, "toString", STRING) => Self::Describe,
        (Class::Provider, "configure", "(Ljava/lang/String;)Ljava/security/Provider;") => Self::Configure,
        (Class::Provider, "isConfigured", "()Z") => Self::Configured,
        (Class::Provider, "put", PUT) => Self::Mutate("put", PUT, 2, false),
        (Class::Provider, "putIfAbsent", PUT) => Self::Mutate("putIfAbsent", PUT, 2, false),
        (Class::Provider, "remove", REMOVE) => Self::Mutate("remove", REMOVE, 1, false),
        (Class::Provider, "remove", "(Ljava/lang/Object;Ljava/lang/Object;)Z") => Self::Mutate("remove", "(Ljava/lang/Object;Ljava/lang/Object;)Z", 2, true),
        (Class::Provider, "replace", PUT) => Self::Mutate("replace", PUT, 2, false),
        (Class::Provider, "replace", "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Z") => Self::Mutate("replace", "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Z", 3, true),
        (Class::Provider, "get", "(Ljava/lang/Object;)Ljava/lang/Object;") => Self::Forward("get", "(Ljava/lang/Object;)Ljava/lang/Object;", 1),
        (Class::Provider, "getOrDefault", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;") => Self::Forward("getOrDefault", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", 2),
        (Class::Provider, "getProperty", "(Ljava/lang/String;)Ljava/lang/String;") => Self::Forward("getProperty", "(Ljava/lang/String;)Ljava/lang/String;", 1),
        (Class::Provider, "keys", "()Ljava/util/Enumeration;") => Self::Forward("keys", "()Ljava/util/Enumeration;", 0),
        (Class::Provider, "elements", "()Ljava/util/Enumeration;") => Self::Forward("elements", "()Ljava/util/Enumeration;", 0),
        (Class::Provider, "keySet", "()Ljava/util/Set;") => Self::Forward("keySet", "()Ljava/util/Set;", 0),
        (Class::Provider, "entrySet", "()Ljava/util/Set;") => Self::Forward("entrySet", "()Ljava/util/Set;", 0),
        (Class::Provider, "values", "()Ljava/util/Collection;") => Self::Forward("values", "()Ljava/util/Collection;", 0),
        (Class::Provider, "forEach", "(Ljava/util/function/BiConsumer;)V") => Self::Forward("forEach", "(Ljava/util/function/BiConsumer;)V", 1),
        (Class::Provider, "replaceAll", "(Ljava/util/function/BiFunction;)V") => Self::Forward("replaceAll", "(Ljava/util/function/BiFunction;)V", 1),
        (Class::Provider, "compute", "(Ljava/lang/Object;Ljava/util/function/BiFunction;)Ljava/lang/Object;") => Self::Mutate("compute", "(Ljava/lang/Object;Ljava/util/function/BiFunction;)Ljava/lang/Object;", 2, false),
        (Class::Provider, "computeIfPresent", "(Ljava/lang/Object;Ljava/util/function/BiFunction;)Ljava/lang/Object;") => Self::Mutate("computeIfPresent", "(Ljava/lang/Object;Ljava/util/function/BiFunction;)Ljava/lang/Object;", 2, false),
        (Class::Provider, "computeIfAbsent", "(Ljava/lang/Object;Ljava/util/function/Function;)Ljava/lang/Object;") => Self::Mutate("computeIfAbsent", "(Ljava/lang/Object;Ljava/util/function/Function;)Ljava/lang/Object;", 2, false),
        (Class::Provider, "merge", "(Ljava/lang/Object;Ljava/lang/Object;Ljava/util/function/BiFunction;)Ljava/lang/Object;") => Self::Mutate("merge", "(Ljava/lang/Object;Ljava/lang/Object;Ljava/util/function/BiFunction;)Ljava/lang/Object;", 3, false),
        (Class::Provider, "putAll", "(Ljava/util/Map;)V") => Self::Bulk(false),
        (Class::Provider, "load", "(Ljava/io/InputStream;)V") => Self::Bulk(true),
        (Class::Provider, "clear", "()V") => Self::Clear,
    }

    pub(super) fn access(self) -> u16 {
        match self {
            Self::Construct(_) => PROTECTED,
            Self::Bulk(_)
            | Self::Forward("entrySet" | "forEach" | "replaceAll", ..)
            | Self::Mutate(..)
            | Self::Clear => PUBLIC | SYNCHRONIZED,
            _ => PUBLIC,
        }
    }

    pub(super) fn since(self) -> u16 {
        match self {
            Self::Construct(true) | Self::VersionText | Self::Configured | Self::Configure => 9,
            _ => 8,
        }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        let layout = Layout::new();
        match self {
            Self::Construct(text) => return construct(class, &layout, text, linker, code),
            Self::Name => field(class, layout.name, 0, code),
            Self::Version => field(class, layout.version, 0, code),
            Self::VersionText => field(class, layout.text, 0, code),
            Self::Info => field(class, layout.info, 0, code),
            Self::Configured => code.push(W::I32Const(1)),
            Self::Configure => permission::error(
                Builtin::UnsupportedOperationException,
                "configure is not supported",
                linker,
                code,
            ),
            Self::Describe => {
                field(class, layout.name, 0, code);
                code.push(W::Call(word(" version ", linker)));
                field(class, layout.text, 0, code);
                code.push(W::Call(linker.concatenate_strings(3)));
            }
            Self::Mutate(name, descriptor, arguments, predicate) => {
                return mutate(class, name, descriptor, arguments, predicate, linker, code);
            }
            Self::Forward(name, descriptor, args) => {
                code.extend((0..=args).map(W::LocalGet));
                code.push(W::Call(properties_method(class, name, descriptor, linker)?));
                let wrapper = match name {
                    "entrySet" | "keySet" => {
                        Some(("unmodifiableSet", "(Ljava/util/Set;)Ljava/util/Set;"))
                    }
                    "values" => Some((
                        "unmodifiableCollection",
                        "(Ljava/util/Collection;)Ljava/util/Collection;",
                    )),
                    _ => None,
                };
                if let Some((name, desc)) = wrapper {
                    code.push(W::Call(static_call(
                        class,
                        Builtin::Collections(Collection::Collections),
                        name,
                        desc,
                        linker,
                    )?));
                }
            }
            Self::Bulk(load) => return bulk(class, load, linker, code),
            Self::Clear => {
                let clear = properties_method(class, "clear", "()V", linker)?;
                code.extend([W::LocalGet(0), W::Call(clear)]);
                for slot in [layout.services, layout.snapshot, layout.legacy, layout.aliases] {
                    permission::store(class, slot, 0, W::RefNull(NULL_REF), code);
                }
                put_identity(class, &layout, 1, linker, code)?;
                return Ok(vec![PAYLOAD]);
            }
        }
        Ok(Vec::new())
    }
}

fn construct<R: Read + Seek>(
    class: u32,
    layout: &Layout,
    text: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let (_, initialize) = collections::constructor(class, PROPERTIES, "()V", linker)?;
    code.extend([W::LocalGet(0), W::Call(initialize)]);
    permission::store(class, layout.name, 0, W::LocalGet(1), code);
    permission::store(class, layout.info, 0, W::LocalGet(3), code);
    if text {
        permission::store(class, layout.text, 0, W::LocalGet(2), code);
        code.extend([W::LocalGet(0), W::RefCastNonNull(HeapType::Concrete(class))]);
        version_number(class, linker, code)?;
        code.push(permission::set(class, layout.version));
    } else {
        let to_string = static_call(
            class,
            Builtin::Wrapper(Primitive::Double),
            "toString",
            "(D)Ljava/lang/String;",
            linker,
        )?;
        permission::store(class, layout.version, 0, W::LocalGet(2), code);
        code.extend([W::LocalGet(2), W::Call(to_string), W::LocalSet(4)]);
        permission::store(class, layout.text, 0, W::LocalGet(4), code);
    }
    put_identity(class, layout, 4, linker, code)?;
    Ok(vec![PAYLOAD, ValType::I32])
}

fn version_number<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let first = virtual_call(Builtin::String, "indexOf", "(I)I", linker)?;
    let later = virtual_call(Builtin::String, "indexOf", "(II)I", linker)?;
    let substring = virtual_call(
        Builtin::String,
        "substring",
        "(II)Ljava/lang/String;",
        linker,
    )?;
    let parse = static_call(
        class,
        Builtin::Wrapper(Primitive::Double),
        "parseDouble",
        "(Ljava/lang/String;)D",
        linker,
    )?;
    code.extend([
        W::Block(BlockType::Result(ValType::F64)),
        W::LocalGet(2),
        W::LocalTee(4),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::F64Const(0.0.into()),
        W::Br(1),
        W::End,
        W::LocalGet(4),
        W::I32Const(i32::from(b'.')),
        W::LocalGet(4),
        W::I32Const(i32::from(b'.')),
        W::Call(first),
        W::I32Const(1),
        W::I32Add,
        W::Call(later),
    ]);
    truncate(substring, false, code);
    for separator in [b'-', b'+'] {
        code.extend([
            W::LocalGet(4),
            W::I32Const(i32::from(separator)),
            W::Call(first),
        ]);
        truncate(substring, true, code);
    }
    exceptions::open_catch(code);
    code.extend([W::LocalGet(4), W::Call(parse), W::Br(2)]);
    exceptions::close_catch(code);
    let failure = linker.exception(Builtin::NumberFormatException);
    code.extend([
        W::LocalTee(4),
        W::RefTestNonNull(HeapType::Concrete(failure)),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(4),
        W::Throw(TAG),
        W::End,
        W::F64Const(0.0.into()),
        W::End,
    ]);
    Ok(())
}

fn truncate(substring: u32, exclude_leading: bool, code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalTee(5),
        W::I32Const(0),
        if exclude_leading {
            W::I32GtS
        } else {
            W::I32GeS
        },
        W::If(BlockType::Empty),
        W::LocalGet(4),
        W::I32Const(0),
        W::LocalGet(5),
        W::Call(substring),
        W::LocalSet(4),
        W::End,
    ]);
}

fn put_identity<R: Read + Seek>(
    class: u32,
    layout: &Layout,
    value: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let put = properties_method(class, "put", PUT, linker)?;
    for (key, slot) in [
        ("Provider.id name", layout.name),
        ("Provider.id version", layout.text),
        ("Provider.id info", layout.info),
    ] {
        field(class, slot, 0, code);
        code.extend([
            W::LocalSet(value),
            W::LocalGet(0),
            W::Call(word(key, linker)),
        ]);
        object_string(value, linker, code)?;
        code.extend([W::Call(put), W::Drop]);
    }
    code.extend([
        W::LocalGet(0),
        W::Call(word("Provider.id className", linker)),
        W::LocalGet(0),
        W::Call(linker.object_class_function()),
        W::Call(virtual_call(Builtin::Class, "getName", STRING, linker)?),
        W::Call(put),
        W::Drop,
    ]);
    Ok(())
}

fn mutate<R: Read + Seek>(
    class: u32,
    name: &str,
    descriptor: &str,
    arguments: u32,
    predicate: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let starts_with = virtual_call(
        Builtin::String,
        "startsWith",
        "(Ljava/lang/String;)Z",
        linker,
    )?;
    code.extend([
        W::LocalGet(1),
        W::RefTestNonNull(HeapType::Concrete(linker.runtime_string())),
        W::If(BlockType::Empty),
        W::LocalGet(1),
        W::Call(word("Provider.", linker)),
        W::Call(starts_with),
        W::If(BlockType::Empty),
        if predicate {
            W::I32Const(0)
        } else {
            W::RefNull(NULL_REF)
        },
        W::Return,
        W::End,
        W::End,
    ]);
    let get = properties_method(class, "get", REMOVE, linker)?;
    let previous = arguments + 1;
    code.extend([
        W::LocalGet(0),
        W::LocalGet(1),
        W::Call(get),
        W::LocalSet(previous),
    ]);
    code.extend((0..=arguments).map(W::LocalGet));
    code.push(W::Call(properties_method(class, name, descriptor, linker)?));
    // Leave the mutation result on the stack while updating the service index.
    super::registry::legacy(class, previous, get, starts_with, linker, code)
}

pub(super) fn properties_method<R: Read + Seek>(
    class: u32,
    name: &str,
    descriptor: &str,
    linker: &mut Linker<R>,
) -> Result<u32> {
    let target = MethodRef {
        class: PROPERTIES.name().into(),
        name: name.into(),
        descriptor: descriptor.into(),
    };
    Ok(linker.special_call(class, &target, false)?.0)
}

// Loading into temporary Properties ensures malformed input cannot leave
// partially installed entries. Both paths must protect the Provider.* keys.
fn bulk<R: Read + Seek>(
    class: u32,
    load: bool,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    use W::*;
    if load {
        let (ty, init) = collections::constructor(class, PROPERTIES, "()V", l)?;
        c.extend([
            StructNewDefault(ty),
            LocalTee(2),
            Call(init),
            LocalGet(2),
            LocalGet(1),
            Call(virtual_call(
                PROPERTIES,
                "load",
                "(Ljava/io/InputStream;)V",
                l,
            )?),
            LocalGet(2),
            LocalSet(1),
        ]);
    }
    let it = Builtin::Collections(Collection::Iterator);
    let entry = Builtin::Collections(Collection::MapEntry);
    c.extend([
        LocalGet(1),
        Call(virtual_call(
            Builtin::Collections(Collection::Map),
            "entrySet",
            "()Ljava/util/Set;",
            l,
        )?),
        Call(virtual_call(
            Builtin::Collections(Collection::Set),
            "iterator",
            "()Ljava/util/Iterator;",
            l,
        )?),
        LocalSet(2),
        Block(BlockType::Empty),
        Loop(BlockType::Empty),
        LocalGet(2),
        Call(virtual_call(it, "hasNext", "()Z", l)?),
        I32Eqz,
        BrIf(1),
        LocalGet(2),
        Call(virtual_call(it, "next", "()Ljava/lang/Object;", l)?),
        LocalSet(3),
        LocalGet(0),
        LocalGet(3),
        Call(virtual_call(entry, "getKey", "()Ljava/lang/Object;", l)?),
        LocalGet(3),
        Call(virtual_call(entry, "getValue", "()Ljava/lang/Object;", l)?),
        Call(virtual_call(
            Builtin::SecurityDomain(Class::Provider),
            "put",
            PUT,
            l,
        )?),
        Drop,
        Br(0),
        End,
        End,
    ]);
    Ok(vec![PAYLOAD, PAYLOAD])
}
