//! SE bootstrap properties. Build copies the map, preserving custom object identity.
use super::*;
use crate::wasm::bytecode::{
    collections::constructor,
    concat::word,
    documents::{nonnull, virtual_call},
    instant::static_call,
};
use W::*;
use wasm_encoder::HeapType;

pub(super) const VALUE: &str = "jakarta/ws/rs/SeBootstrap$UnjwConfiguration";
pub(super) const BUILDER: &str = "jakarta/ws/rs/SeBootstrap$UnjwBuilder";
const PORT: &str = "jakarta.ws.rs.SeBootstrap.Port";
const PROTOCOL: &str = "jakarta.ws.rs.SeBootstrap.Protocol";
const GET: &str = "(Ljava/lang/Object;)Ljava/lang/Object;";
const MAP: &str = "java/util/HashMap";
const AUTH: &str = "jakarta/ws/rs/SeBootstrap$Configuration$SSLClientAuthentication";
const PUT: &str = "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;";
pub(super) const KEYS: &[(&str, &str, &str)] = &[
    ("protocol", PROTOCOL, "java/lang/String"),
    ("host", "jakarta.ws.rs.SeBootstrap.Host", "java/lang/String"),
    ("port", PORT, "java/lang/Integer"),
    (
        "rootPath",
        "jakarta.ws.rs.SeBootstrap.RootPath",
        "java/lang/String",
    ),
    (
        "sslContext",
        "jakarta.ws.rs.SeBootstrap.SSLContext",
        "javax/net/ssl/SSLContext",
    ),
    (
        "sslClientAuthentication",
        "jakarta.ws.rs.SeBootstrap.SSLClientAuthentication",
        AUTH,
    ),
];

fn map(id: u32, c: &mut Vec<W<'static>>) {
    c.extend([
        LocalGet(0),
        RefCastNonNull(HeapType::Concrete(id)),
        StructGet {
            struct_type_index: id,
            field_index: 0,
        },
    ]);
}

pub(super) fn create<R: Read + Seek>(
    id: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let (ty, init) = constructor(id, builtin(MAP), "()V", l)?;
    c.extend([
        StructNewDefault(ty),
        LocalTee(1),
        Call(init),
        LocalGet(1),
        StructNew(l.builtin_instance(builtin(BUILDER))),
    ]);
    Ok(vec![PAYLOAD])
}

pub(super) fn emit<R: Read + Seek>(
    owner: &str,
    name: &str,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    if name == "build" {
        let (ty, init) = constructor(id, builtin(MAP), "(Ljava/util/Map;)V", l)?;
        c.extend([StructNewDefault(ty), LocalTee(1)]);
        map(id, c);
        c.extend([
            Call(init),
            // Resolve -1 like an absent port on the snapshot only. A builder
            // can be reused with another scheme, and zero requests an OS port.
            I32Const(-1),
            Call(static_call(
                id,
                builtin("java/lang/Integer"),
                "valueOf",
                "(I)Ljava/lang/Integer;",
                l,
            )?),
            LocalGet(1),
            Call(word(PORT, l)),
            Call(virtual_call(builtin(MAP), "get", GET, l)?),
            Call(virtual_call(
                builtin("java/lang/Integer"),
                "equals",
                "(Ljava/lang/Object;)Z",
                l,
            )?),
            If(BlockType::Empty),
            LocalGet(1),
            Call(word(PORT, l)),
            Call(virtual_call(builtin(MAP), "remove", GET, l)?),
            Drop,
            End,
            LocalGet(1),
            StructNew(l.builtin_instance(builtin(VALUE))),
        ]);
        return Ok(vec![PAYLOAD]);
    }
    nonnull(1, l, c);
    if owner == VALUE {
        map(id, c);
        c.extend([
            LocalGet(1),
            Call(virtual_call(
                builtin(MAP),
                "get",
                "(Ljava/lang/Object;)Ljava/lang/Object;",
                l,
            )?),
            LocalTee(2),
            RefIsNull,
            If(BlockType::Empty),
        ]);
        // Resolve defaults only on a miss. In particular avoid TLS initialization
        // just because an application constructed a plain HTTP configuration.
        for &(method, key, ty) in KEYS {
            c.extend([
                LocalGet(1),
                Call(word(key, l)),
                Call(virtual_call(
                    Builtin::String,
                    "equals",
                    "(Ljava/lang/Object;)Z",
                    l,
                )?),
                If(BlockType::Empty),
            ]);
            match method {
                "protocol" => c.push(Call(word("HTTP", l))),
                "host" => c.push(Call(word("localhost", l))),
                "rootPath" => c.push(Call(word("/", l))),
                "port" => {
                    c.push(Call(word("HTTPS", l)));
                    map(id, c);
                    c.extend([
                        Call(word(PROTOCOL, l)),
                        Call(virtual_call(builtin(MAP), "get", GET, l)?),
                        Call(virtual_call(
                            Builtin::String,
                            "equalsIgnoreCase",
                            "(Ljava/lang/String;)Z",
                            l,
                        )?),
                        If(BlockType::Result(ValType::I32)),
                        I32Const(8443),
                        Else,
                        I32Const(8080),
                        End,
                        Call(static_call(
                            id,
                            builtin(ty),
                            "valueOf",
                            "(I)Ljava/lang/Integer;",
                            l,
                        )?),
                    ]);
                }
                "sslContext" => c.push(Call(static_call(
                    id,
                    builtin(ty),
                    "getDefault",
                    "()Ljavax/net/ssl/SSLContext;",
                    l,
                )?)),
                _ => c.extend([
                    Call(word("NONE", l)),
                    Call(static_call(
                        id,
                        builtin(ty),
                        "valueOf",
                        &format!("(Ljava/lang/String;)L{ty};"),
                        l,
                    )?),
                ]),
            }
            c.extend([Return, End]);
        }
        c.extend([End, LocalGet(2)]);
        return Ok(vec![PAYLOAD]);
    }
    let put = virtual_call(builtin(MAP), "put", PUT, l)?;
    if name == "from" {
        let apply = virtual_call(builtin("java/util/function/BiFunction"), "apply", PUT, l)?;
        let optional = builtin("java/util/Optional");
        let present = virtual_call(optional, "isPresent", "()Z", l)?;
        let get = virtual_call(optional, "get", "()Ljava/lang/Object;", l)?;
        for &(_, key, ty) in KEYS {
            let key = word(key, l);
            let ty = l.classes.load(ty)?;
            c.extend([
                LocalGet(1),
                Call(key),
                Call(l.class_mirror(ty).1),
                Call(apply),
                LocalTee(2),
                Call(present),
                If(BlockType::Empty),
            ]);
            map(id, c);
            c.extend([Call(key), LocalGet(2), Call(get), Call(put), Drop, End]);
        }
        c.push(LocalGet(0));
        return Ok(vec![PAYLOAD]);
    }
    map(id, c);
    c.extend([LocalGet(1), LocalGet(2), Call(put), Drop, LocalGet(0)]);
    Ok(vec![])
}
