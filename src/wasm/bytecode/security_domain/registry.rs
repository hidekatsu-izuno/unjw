//! Java security services registered through putService or provider properties.

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, HeapType, Instruction as W, ValType};

use crate::java::classfile::{PROTECTED, PUBLIC};
use crate::wasm::bytecode::{
    collections::{self, Class as Collection},
    concat::word,
    documents::{field, nonnull, virtual_call},
    exceptions::{Builtin, PAYLOAD},
    instant::static_call,
    link::{Linker, NULL_REF},
};

use super::{Class, permission, provider, service};

const INDEX: u32 = 2;
const SERVICE: u32 = 3;
const TYPE: u32 = 4;
const ALGORITHM: u32 = 5;
const PROPERTY: u32 = 6;
const CURSOR: u32 = 7;
const ELEMENT: u32 = 8;
const ENTRY: u32 = 9;
const OBJECT: &str = "()Ljava/lang/Object;";
const GET: &str = "(Ljava/lang/Object;)Ljava/lang/Object;";
const PUT: &str = "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;";
const MAP: Builtin = Builtin::Collections(Collection::HashMap);
const ITERATOR: Builtin = Builtin::Collections(Collection::Iterator);
const PROVIDER_SERVICE: Builtin = Builtin::SecurityDomain(Class::ProviderService);
const SERVICE_KEY: Builtin = Builtin::SecurityDomain(Class::ServiceKey);

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Lookup,
    Services,
    Modify(bool),
    KeyHash,
    KeyEquals,
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, _name, _descriptor => Self;
        (Class::Provider, "getService", "(Ljava/lang/String;Ljava/lang/String;)Ljava/security/Provider$Service;") => Self::Lookup,
        (Class::Provider, "getServices", "()Ljava/util/Set;") => Self::Services,
        (Class::Provider, "putService", "(Ljava/security/Provider$Service;)V") => Self::Modify(true),
        (Class::Provider, "removeService", "(Ljava/security/Provider$Service;)V") => Self::Modify(false),
        (Class::ServiceKey, "hashCode", "()I") => Self::KeyHash,
        (Class::ServiceKey, "equals", "(Ljava/lang/Object;)Z") => Self::KeyEquals,
    }

    pub(super) fn access(self) -> u16 {
        if matches!(self, Self::Modify(_)) {
            PROTECTED
        } else {
            PUBLIC
        }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        let layout = provider::Layout::new();
        match self {
            Self::Lookup => return lookup(class, &layout, linker, code),
            Self::Services => return services(class, &layout, linker, code),
            Self::Modify(add) => return modify(class, &layout, add, linker, code),
            Self::KeyHash => {
                let hash = virtual_call(Builtin::String, "hashCode", "()I", linker)?;
                field(class, 0, 0, code);
                if linker.classes.target_release() == 11 {
                    code.extend([
                        W::LocalTee(1),
                        W::RefIsNull,
                        W::If(BlockType::Result(ValType::I32)),
                        W::I32Const(0),
                        W::Else,
                        W::LocalGet(1),
                        W::Call(hash),
                        W::End,
                        W::I32Const(31),
                        W::I32Mul,
                        W::I32Const(31 * 31),
                        W::I32Add,
                    ]);
                } else {
                    code.push(W::Call(hash));
                }
                field(class, 1, 0, code);
                code.extend([W::Call(hash), W::I32Add]);
                if linker.classes.target_release() == 11 {
                    return Ok(vec![PAYLOAD]);
                }
            }
            Self::KeyEquals => {
                let equals = linker.string_equals();
                code.extend([
                    W::LocalGet(1),
                    W::RefTestNonNull(HeapType::Concrete(class)),
                    W::If(BlockType::Result(ValType::I32)),
                ]);
                for slot in 0..2 {
                    field(class, slot, 0, code);
                    field(class, slot, 1, code);
                    code.push(W::Call(equals));
                }
                code.extend([W::I32And, W::Else, W::I32Const(0), W::End]);
            }
        }
        Ok(Vec::new())
    }
}

fn key<R: Read + Seek>(
    kind: u32,
    algorithm: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.push(W::LocalGet(kind));
    service::change_case(algorithm, true, linker, code)?;
    code.push(W::StructNew(linker.builtin_instance(SERVICE_KEY)));
    Ok(())
}

fn lookup<R: Read + Seek>(
    class: u32,
    layout: &provider::Layout,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    // OpenJDK 11 uses Objects.hash for its composite key, including a null type.
    if linker.classes.target_release() != 11 {
        nonnull(1, linker, code);
    }
    nonnull(2, linker, code);
    // Explicit services take precedence over legacy property registrations.
    for slot in [layout.services, layout.legacy] {
        field(class, slot, 0, code);
        code.extend([
            W::LocalTee(3),
            W::RefIsNull,
            W::If(BlockType::Empty),
            W::Else,
            W::LocalGet(3),
        ]);
        key(1, 2, linker, code)?;
        code.extend([
            W::Call(virtual_call(MAP, "get", GET, linker)?),
            W::LocalTee(3),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::LocalGet(3),
            W::Return,
            W::End,
            W::End,
        ]);
    }
    // Resolve chains at lookup time so property insertion order doesn't matter.
    // A valid path cannot traverse more edges than there are alias entries.
    code.push(W::Block(BlockType::Empty));
    for (slot, local) in [(layout.aliases, 4), (layout.legacy, 5)] {
        field(class, slot, 0, code);
        code.extend([W::LocalTee(local), W::RefIsNull, W::BrIf(0)]);
    }
    let get = virtual_call(MAP, "get", GET, linker)?;
    code.extend([
        W::LocalGet(4),
        W::Call(virtual_call(MAP, "size", "()I", linker)?),
        W::LocalSet(6),
        W::Loop(BlockType::Empty),
        W::LocalGet(6),
        W::I32Eqz,
        W::BrIf(1),
        W::LocalGet(4),
    ]);
    key(1, 2, linker, code)?;
    code.extend([
        W::Call(get),
        W::LocalTee(2),
        W::RefIsNull,
        W::BrIf(1),
        W::LocalGet(5),
    ]);
    key(1, 2, linker, code)?;
    code.extend([
        W::Call(get),
        W::LocalTee(3),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(3),
        W::Return,
        W::End,
        W::LocalGet(6),
        W::I32Const(1),
        W::I32Sub,
        W::LocalSet(6),
        W::Br(0),
        W::End,
        W::End,
        W::RefNull(NULL_REF),
    ]);
    Ok(vec![PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32])
}

fn services<R: Read + Seek>(
    class: u32,
    layout: &provider::Layout,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let concrete_set = Builtin::Collections(Collection::LinkedHashSet);
    let (set, create_from_values) =
        collections::constructor(class, concrete_set, "(Ljava/util/Collection;)V", linker)?;
    let (_, create_empty) = collections::constructor(class, concrete_set, "()V", linker)?;
    let collections = Builtin::Collections(Collection::Collections);
    let freeze = static_call(
        class,
        collections,
        "unmodifiableSet",
        "(Ljava/util/Set;)Ljava/util/Set;",
        linker,
    )?;
    field(class, layout.snapshot, 0, code);
    code.extend([W::LocalTee(1), W::RefIsNull, W::If(BlockType::Empty)]);
    code.extend([W::StructNewDefault(set), W::LocalSet(1)]);
    field(class, layout.services, 0, code);
    code.extend([
        W::LocalTee(2),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(1),
        W::Call(create_empty),
        W::Else,
        W::LocalGet(1),
        W::LocalGet(2),
        W::Call(virtual_call(
            MAP,
            "values",
            "()Ljava/util/Collection;",
            linker,
        )?),
        W::Call(create_from_values),
        W::End,
    ]);
    field(class, layout.legacy, 0, code);
    code.extend([
        W::LocalTee(2),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(1),
        W::LocalGet(2),
        W::Call(virtual_call(
            MAP,
            "values",
            "()Ljava/util/Collection;",
            linker,
        )?),
        W::Call(virtual_call(
            concrete_set,
            "addAll",
            "(Ljava/util/Collection;)Z",
            linker,
        )?),
        W::Drop,
        W::End,
        W::LocalGet(1),
        W::Call(freeze),
        W::LocalSet(1),
    ]);
    permission::store(class, layout.snapshot, 0, W::LocalGet(1), code);
    code.extend([W::End, W::LocalGet(1)]);
    Ok(vec![PAYLOAD; 2])
}

fn modify<R: Read + Seek>(
    class: u32,
    layout: &provider::Layout,
    add: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    nonnull(1, linker, code);
    let service = linker.builtin_instance(PROVIDER_SERVICE);
    if add {
        field(service, service::PROVIDER, 1, code);
        code.extend([W::LocalGet(0), W::RefEq, W::I32Eqz, W::If(BlockType::Empty)]);
        permission::error(
            Builtin::IllegalArgumentException,
            "service.getProvider() must match this Provider object",
            linker,
            code,
        );
        code.push(W::End);
    }
    field(class, layout.services, 0, code);
    code.extend([W::LocalTee(INDEX), W::RefIsNull, W::If(BlockType::Empty)]);
    if add {
        let (map, initialize) = collections::constructor(class, MAP, "()V", linker)?;
        code.extend([
            W::StructNewDefault(map),
            W::LocalTee(INDEX),
            W::Call(initialize),
        ]);
        permission::store(class, layout.services, 0, W::LocalGet(INDEX), code);
    } else {
        code.push(W::Return);
    }
    code.push(W::End);

    service_type(service, 1, code);
    code.push(W::LocalGet(INDEX));
    key(TYPE, ALGORITHM, linker, code)?;
    code.extend([
        W::Call(virtual_call(MAP, "get", GET, linker)?),
        W::LocalTee(SERVICE),
        if add { W::RefIsNull } else { W::LocalGet(1) },
        if add { W::I32Eqz } else { W::RefEq },
        W::If(BlockType::Empty),
    ]);
    // A match through an alias does not identify that service's primary entry.
    if add {
        field(service, service::ALGORITHM, SERVICE, code);
        code.push(W::LocalSet(ELEMENT));
        code.push(W::LocalGet(INDEX));
        key(TYPE, ELEMENT, linker, code)?;
        code.extend([
            W::Call(virtual_call(MAP, "get", GET, linker)?),
            W::LocalGet(SERVICE),
            W::RefEq,
            W::If(BlockType::Empty),
        ]);
    }
    permission::store(class, layout.snapshot, 0, W::RefNull(NULL_REF), code);
    change_service(class, service, false, linker, code)?;
    if add {
        code.push(W::End);
    }
    code.push(W::End);

    if add {
        code.extend([W::LocalGet(1), W::LocalSet(SERVICE)]);
        permission::store(class, layout.snapshot, 0, W::RefNull(NULL_REF), code);
        change_service(class, service, true, linker, code)?;
    }
    Ok(vec![PAYLOAD; 8])
}

fn service_type(service: u32, source: u32, code: &mut Vec<W<'static>>) {
    field(service, service::TYPE, source, code);
    code.push(W::LocalSet(TYPE));
    field(service, service::ALGORITHM, source, code);
    code.push(W::LocalSet(ALGORITHM));
}

fn change_service<R: Read + Seek>(
    class: u32,
    service: u32,
    add: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    service_type(service, SERVICE, code);
    change_entry(add, ALGORITHM, linker, code)?;
    field(service, service::ALIASES, SERVICE, code);
    let string = linker.runtime_string();
    each(linker, code, |linker, code| {
        linker.checked_cast(string, ELEMENT, code);
        code.push(W::LocalSet(ELEMENT));
        change_entry(add, ELEMENT, linker, code)
    })?;
    change_properties(class, service, add, linker, code)
}

fn change_entry<R: Read + Seek>(
    add: bool,
    algorithm: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.push(W::LocalGet(INDEX));
    key(TYPE, algorithm, linker, code)?;
    if add {
        code.extend([
            W::LocalGet(SERVICE),
            W::Call(virtual_call(MAP, "put", PUT, linker)?),
        ]);
    } else {
        code.push(W::Call(virtual_call(MAP, "remove", GET, linker)?));
    }
    code.push(W::Drop);
    Ok(())
}

fn change_properties<R: Read + Seek>(
    class: u32,
    service: u32,
    add: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let property = if add {
        provider::properties_method(class, "put", PUT, linker)?
    } else {
        provider::properties_method(class, "remove", GET, linker)?
    };
    let dot = word(".", linker);
    code.extend([
        W::LocalGet(TYPE),
        W::Call(dot),
        W::LocalGet(ALGORITHM),
        W::Call(linker.concatenate_strings(3)),
        W::LocalSet(PROPERTY),
        W::LocalGet(0),
        W::LocalGet(PROPERTY),
    ]);
    if add {
        field(service, service::IMPLEMENTATION, SERVICE, code);
    }
    code.extend([W::Call(property), W::Drop]);

    field(service, service::ALIASES, SERVICE, code);
    each(linker, code, |linker, code| {
        code.extend([
            W::LocalSet(ELEMENT),
            W::LocalGet(0),
            W::Call(word("Alg.Alias.", linker)),
            W::LocalGet(TYPE),
            W::Call(dot),
            W::LocalGet(ELEMENT),
            W::Call(linker.concatenate_strings(4)),
        ]);
        if add {
            code.push(W::LocalGet(ALGORITHM));
        }
        code.extend([W::Call(property), W::Drop]);
        Ok(())
    })?;

    field(service, service::ATTRIBUTES, SERVICE, code);
    code.push(W::Call(virtual_call(
        MAP,
        "entrySet",
        "()Ljava/util/Set;",
        linker,
    )?));
    let entry = Builtin::Collections(Collection::MapEntry);
    let key_text = virtual_call(Builtin::Object, "toString", "()Ljava/lang/String;", linker)?;
    each(linker, code, |linker, code| {
        code.extend([
            W::LocalSet(ENTRY),
            W::LocalGet(0),
            W::LocalGet(PROPERTY),
            W::Call(word(" ", linker)),
            W::LocalGet(ENTRY),
            W::Call(virtual_call(entry, "getKey", OBJECT, linker)?),
            W::Call(key_text),
            W::Call(linker.concatenate_strings(3)),
        ]);
        if add {
            code.extend([
                W::LocalGet(ENTRY),
                W::Call(virtual_call(entry, "getValue", OBJECT, linker)?),
            ]);
        }
        code.extend([W::Call(property), W::Drop]);
        Ok(())
    })
}

fn each<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
    body: impl FnOnce(&mut Linker<R>, &mut Vec<W<'static>>) -> Result<()>,
) -> Result<()> {
    code.extend([
        W::Call(virtual_call(
            Builtin::Collections(Collection::Iterable),
            "iterator",
            "()Ljava/util/Iterator;",
            linker,
        )?),
        W::LocalSet(CURSOR),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(CURSOR),
        W::Call(virtual_call(ITERATOR, "hasNext", "()Z", linker)?),
        W::I32Eqz,
        W::BrIf(1),
        W::LocalGet(CURSOR),
        W::Call(virtual_call(ITERATOR, "next", OBJECT, linker)?),
    ]);
    body(linker, code)?;
    code.extend([W::Br(0), W::End, W::End]);
    Ok(())
}

// Index the legacy "type.algorithm" property without rewriting the provider's
// original properties. Conditional mutations may leave the old value intact.
pub(super) fn legacy<R: Read + Seek>(
    class: u32,
    previous: u32,
    get: u32,
    starts_with: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    use W::*;
    let layout = provider::Layout::new();
    let value = previous + 1;
    let kind = previous + 2;
    let algorithm = previous + 3;
    let index = previous + 4;
    let entry = previous + 5;
    let dot = previous + 6;
    let alias = previous + 7;
    let string = HeapType::Concrete(linker.runtime_string());
    let find = virtual_call(Builtin::String, "indexOf", "(I)I", linker)?;
    let (map, init) = collections::constructor(class, MAP, "()V", linker)?;
    let (service, construct) = collections::constructor(
        class,
        PROVIDER_SERVICE,
        "(Ljava/security/Provider;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/util/List;Ljava/util/Map;)V",
        linker,
    )?;
    code.extend([
        Block(BlockType::Empty),
        LocalGet(1),
        RefTestNonNull(string),
        I32Eqz,
        BrIf(0),
        LocalGet(0),
        LocalGet(1),
        Call(get),
        LocalTee(value),
        LocalGet(previous),
        RefEq,
        BrIf(0),
        LocalGet(1),
        Call(word("Alg.Alias.", linker)),
        Call(starts_with),
        LocalTee(alias),
        If(BlockType::Empty),
        LocalGet(1),
        I32Const("Alg.Alias.".len() as i32),
        Call(virtual_call(Builtin::String, "substring", "(I)Ljava/lang/String;", linker)?),
        LocalSet(1),
        End,
        LocalGet(1),
        I32Const('.' as i32),
        Call(find),
        LocalTee(dot),
        I32Const(0),
        I32LeS,
        BrIf(0),
        LocalGet(1),
        I32Const(' ' as i32),
        Call(find),
        I32Const(0),
        I32GeS,
        BrIf(0),
        LocalGet(1),
        I32Const(0),
        LocalGet(dot),
        Call(virtual_call(
            Builtin::String,
            "substring",
            "(II)Ljava/lang/String;",
            linker,
        )?),
        LocalSet(kind),
        LocalGet(1),
        LocalGet(dot),
        I32Const(1),
        I32Add,
        Call(virtual_call(
            Builtin::String,
            "substring",
            "(I)Ljava/lang/String;",
            linker,
        )?),
        LocalTee(algorithm),
        Call(virtual_call(Builtin::String, "length", "()I", linker)?),
        I32Eqz,
        BrIf(0),
    ]);
    code.extend([LocalGet(alias), If(BlockType::Result(PAYLOAD))]);
    field(class, layout.aliases, 0, code);
    code.push(Else);
    field(class, layout.legacy, 0, code);
    code.extend([
        End,
        LocalSet(index),
        LocalGet(value),
        RefTestNonNull(string),
        If(BlockType::Empty),
        LocalGet(index),
        RefIsNull,
        If(BlockType::Empty),
        StructNewDefault(map),
        LocalTee(index),
        Call(init),
    ]);
    code.extend([LocalGet(alias), If(BlockType::Empty)]);
    permission::store(class, layout.aliases, 0, LocalGet(index), code);
    code.push(Else);
    permission::store(class, layout.legacy, 0, LocalGet(index), code);
    code.extend([End, End, LocalGet(alias), If(BlockType::Empty), LocalGet(value), LocalSet(entry), Else]);
    code.extend([
        StructNewDefault(service),
        LocalTee(entry),
        LocalGet(0),
        LocalGet(kind),
        LocalGet(algorithm),
        LocalGet(value),
        RefNull(NULL_REF),
        RefNull(NULL_REF),
        Call(construct),
        End,
        LocalGet(index),
    ]);
    key(kind, algorithm, linker, code)?;
    code.extend([
        LocalGet(entry),
        Call(virtual_call(MAP, "put", PUT, linker)?),
        Drop,
        Else,
        LocalGet(index),
        RefIsNull,
        BrIf(1),
        LocalGet(index),
    ]);
    key(kind, algorithm, linker, code)?;
    code.extend([Call(virtual_call(MAP, "remove", GET, linker)?), Drop, End]);
    permission::store(class, layout.snapshot, 0, RefNull(NULL_REF), code);
    code.push(End);
    Ok(vec![
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        ValType::I32,
        ValType::I32,
    ])
}
