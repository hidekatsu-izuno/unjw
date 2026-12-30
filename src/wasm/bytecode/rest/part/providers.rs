//! EntityPart builders have no Client. Discover only explicit application
//! providers and keep instances local to the guest. Never use client indexes.
use super::*;
use crate::wasm::bytecode::Value;
use crate::wasm::bytecode::rest::client::provider::{
    SETTINGS,
    bodies::{ARGS, READER, SIG, WRITER},
};
use std::collections::BTreeMap;
pub(in crate::wasm::bytecode::rest) const FACTORY: &str = "(I)Ljava/util/List;";
const TOKEN: &str = "jakarta/ws/rs/core/GenericType";
const ANNS: &str = "[Ljava/lang/annotation/Annotation;";
const MULTI: &str = "jakarta/ws/rs/core/MultivaluedMap";

fn annotated<R: Read + Seek>(contract: &str, l: &mut Linker<R>) -> Vec<String> {
    if !l.classes.may_supply_spi(contract) {
        return vec![];
    }
    contracts::candidates(contract, l)
        .iter()
        .filter_map(|(_, name, _)| {
            let file = l.classes.bean_file(name)?;
            let public = crate::java::classfile::PUBLIC;
            if file.access & public == 0
                || !file
                    .methods
                    .iter()
                    .any(|m| m.name == "<init>" && m.descriptor == "()V" && m.access & public != 0)
            {
                return None;
            }
            let annotations = file
                .runtime_annotations(|d| d == "Ljakarta/ws/rs/ext/Provider;")
                .ok()?;
            (!annotations.is_empty()).then(|| name.clone())
        })
        .collect()
}
pub(in crate::wasm::bytecode::rest) fn enabled<R: Read + Seek>(
    read: bool,
    l: &mut Linker<R>,
) -> bool {
    !annotated(if read { READER } else { WRITER }, l).is_empty()
}
// Servlet requests use the selected Application. Standalone EntityPart
// builders retain independent annotation discovery in the same deployment.
pub(in crate::wasm::bytecode::rest) fn servlet_writers<R: Read + Seek>(l: &mut Linker<R>) -> bool {
    match l.classes.rest_providers() {
        Some(contracts) => contracts.contains_key(WRITER),
        None => enabled(false, l),
    }
}

pub(in crate::wasm::bytecode::rest) fn servlet_kind<R: Read + Seek>(
    kind: i32,
    l: &Linker<R>,
) -> i32 {
    if l.classes.rest_providers().is_some() {
        kind + 3
    } else {
        kind
    }
}

pub(in crate::wasm::bytecode::rest) fn factory<R: Read + Seek>(
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let mut instances = BTreeMap::new();
    let (list, init) = constructor(id, builtin("java/util/ArrayList"), "()V", l)?;
    // 0 writer, 1 reader, 2 parameter converter. A class implementing
    // several contracts shares the instance regardless of lookup order.
    let contracts = [(2, server::converters::PROVIDER), (1, READER), (0, WRITER)];
    let mut selections = Vec::new();
    if let Some(explicit) = l.classes.rest_providers() {
        for (kind, contract) in contracts {
            selections.push((
                kind + 3,
                explicit.get(contract).cloned().unwrap_or_default(),
            ));
        }
    }
    for (kind, contract) in contracts {
        selections.push((kind, annotated(contract, l)));
    }
    for (kind, names) in selections {
        if kind != 0 {
            c.extend([LocalGet(0), I32Const(kind), I32Eq, If(E)]);
        }
        let cache = l.global(Value::Ref(list));
        c.extend([
            GlobalGet(cache),
            RefIsNull,
            If(E),
            StructNewDefault(list),
            LocalTee(1),
            Call(init),
        ]);
        for name in names {
            let class = l.classes.load(&name)?;
            let slot = *instances
                .entry(name)
                .or_insert_with(|| l.global(Value::Ref(class)));
            c.extend([
                GlobalGet(slot),
                RefIsNull,
                If(E),
                Call(l.class_mirror(class).1),
                call("java/lang/Class", "newInstance", OBJ, l)?,
                cast(class),
                GlobalSet(slot),
                End,
                LocalGet(1),
                GlobalGet(slot),
                call("java/util/List", "add", "(Ljava/lang/Object;)Z", l)?,
                Drop,
            ]);
        }
        c.extend([
            LocalGet(1),
            cast(list),
            GlobalSet(cache),
            End,
            GlobalGet(cache),
        ]);
        if kind != 0 {
            c.extend([Return, End]);
        }
    }
    Ok(vec![PAYLOAD])
}

// build() locals 1 content, 2 headers, 3 raw, 4 media, 5 generic,
// 6 annotations, 7 writer, 8 output stream, 9 mutable header copy.
pub(super) fn write<R: Read + Seek>(id: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let token = l.classes.load_builtin(builtin(TOKEN));
    c.push(LocalGet(3));
    l.type_test(token, c);
    c.extend([
        If(E),
        LocalGet(3),
        call(TOKEN, "getType", "()Ljava/lang/reflect/Type;", l)?,
        LocalSet(5),
        LocalGet(3),
        call(TOKEN, "getRawType", "()Ljava/lang/Class;", l)?,
        LocalSet(3),
        Else,
        LocalGet(3),
        LocalSet(5),
        End,
    ]);
    write_selected(id, false, l, c)?;
    // Reuse the builder's defensive list copies after applying writer edits.
    multivalued::header_map(id, 2, l, c)?;
    c.extend([
        NULL,
        NULL,
        LocalGet(2),
        NULL,
        NULL,
        StructNew(id),
        LocalGet(9),
        call(
            BUILDER_API,
            "headers",
            "(Ljakarta/ws/rs/core/MultivaluedMap;)Ljakarta/ws/rs/core/EntityPart$Builder;",
            l,
        )?,
        Drop,
        Else,
    ]);
    Ok(())
}

// The caller supplies the declared raw type, generic type and media
// in slots 3..5. Leave an open if so each caller can supply its fallback.
pub(in crate::wasm::bytecode::rest) fn write_selected<R: Read + Seek>(
    id: u32,
    servlet: bool,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let annotations = l.classes.load(ANNS)?;
    c.extend([
        I32Const(if servlet { servlet_kind(0, l) } else { 0 }),
        Call(static_call(
            id,
            builtin(SETTINGS),
            "partProviders",
            FACTORY,
            l,
        )?),
        LocalGet(3),
        LocalGet(5),
        I32Const(0),
        ArrayNewDefault(annotations),
        LocalTee(6),
        LocalGet(4),
        Call(static_call(id, builtin(SETTINGS), "findWriter", SIG, l)?),
        LocalTee(7),
        RefIsNull,
        I32Eqz,
        If(E),
    ]);
    let out = "java/io/ByteArrayOutputStream";
    let (stream, init) = constructor(id, builtin(out), "()V", l)?;
    let (map, copy) = constructor(
        id,
        builtin(multivalued::HASH),
        "(Ljakarta/ws/rs/core/MultivaluedMap;)V",
        l,
    )?;
    c.extend([
        StructNewDefault(stream),
        LocalTee(8),
        Call(init),
        StructNewDefault(map),
        LocalTee(9),
        LocalGet(2),
        StructNew(map),
        Call(copy),
        LocalGet(7),
        LocalGet(1),
        LocalGet(3),
        LocalGet(5),
        LocalGet(6),
        LocalGet(4),
        LocalGet(9),
        LocalGet(8),
        call(
            WRITER,
            "writeTo",
            &format!("(Ljava/lang/Object;{ARGS}L{MULTI};Ljava/io/OutputStream;)V"),
            l,
        )?,
        LocalGet(8),
        call(out, "toByteArray", "()[B", l)?,
        LocalSet(1),
    ]);
    Ok(())
}

// getContent() locals 7 generic, 8 annotations, 9 reader, 10 media.
pub(super) fn read<R: Read + Seek>(
    id: u32,
    desc: &str,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let annotations = l.classes.load(ANNS)?;
    field(id, TYPE, 0, c);
    c.extend([
        LocalSet(10),
        I32Const(1),
        Call(static_call(
            id,
            builtin(SETTINGS),
            "partProviders",
            FACTORY,
            l,
        )?),
        LocalGet(3),
        LocalGet(1),
    ]);
    if desc.contains("GenericType;") {
        c.push(call(TOKEN, "getType", "()Ljava/lang/reflect/Type;", l)?);
    }
    c.extend([
        LocalTee(7),
        I32Const(0),
        ArrayNewDefault(annotations),
        LocalTee(8),
        LocalGet(10),
        Call(static_call(id, builtin(SETTINGS), "findReader", SIG, l)?),
        LocalTee(9),
        RefIsNull,
        I32Eqz,
        If(E),
        LocalGet(9),
        LocalGet(3),
        LocalGet(7),
        LocalGet(8),
        LocalGet(10),
    ]);
    field(id, HEADERS, 0, c);
    c.extend([
        LocalGet(2),
        call(
            READER,
            "readFrom",
            &format!("({ARGS}L{MULTI};Ljava/io/InputStream;)Ljava/lang/Object;"),
            l,
        )?,
        LocalSet(4),
        Else,
    ]);
    Ok(())
}
