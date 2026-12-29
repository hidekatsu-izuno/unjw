//! Built-in REST client. All targets and invocations share the
//! original client's lifetime. Only mutable configuration is copied.
use super::*;
use crate::wasm::bytecode::documents::{cast, field, nonnull_with};
mod asynchronous;
pub(in crate::wasm::bytecode::rest) mod bodies;
mod features;
pub(in crate::wasm::bytecode::rest) mod filters;
pub(in crate::wasm::bytecode::rest) mod interceptors;
pub(in crate::wasm::bytecode::rest) mod multipart;
mod registry;
mod request;
pub(in crate::wasm::bytecode::rest) mod sse;
mod stores;
mod transport;
pub(in crate::wasm::bytecode::rest) const FACTORY: &str = "jakarta/ws/rs/client/ClientBuilder$Unjw";
const CLIENT: &str = "jakarta/ws/rs/client/Client";
const LIVE: &str = "jakarta/ws/rs/client/Client$Unjw";
const TARGET: &str = "jakarta/ws/rs/client/WebTarget";
const WEB: &str = "jakarta/ws/rs/client/WebTarget$Unjw";
const CONFIGURABLE: &str = "jakarta/ws/rs/core/Configurable";
const CONFIG: &str = "jakarta/ws/rs/core/Configuration";
pub(in crate::wasm::bytecode::rest) const SETTINGS: &str =
    "jakarta/ws/rs/core/Configuration$UnjwClient";
const REQUEST: &str = "jakarta/ws/rs/client/Invocation$Builder";
const PENDING: &str = "jakarta/ws/rs/client/Invocation$UnjwBuilder";
const INVOCATION: &str = "jakarta/ws/rs/client/Invocation";
const CALL: &str = "jakarta/ws/rs/client/Invocation$Unjw";
const URI: &str = "jakarta/ws/rs/core/UriBuilder";
const RESPONSE: &str = "jakarta/ws/rs/core/Response";
const RB: &str = "jakarta/ws/rs/core/Response$ResponseBuilder";
const MAP: &str = "java/util/Map";
const GET: &str = "(Ljava/lang/Object;)Ljava/lang/Object;";
const INVALID: Builtin = Builtin::IllegalArgumentException;
const STATE: Builtin = Builtin::IllegalStateException;
type Code = Vec<W<'static>>;
pub(in crate::wasm::bytecode::rest) fn register(api: &mut Vec<Interface>) {
    asynchronous::register(api);
    for (owner, base, extra) in [
        (asynchronous::ASYNC, "jakarta/ws/rs/client/AsyncInvoker", ""),
        (asynchronous::REACTIVE, asynchronous::STAGE, ""),
        (features::CONTEXT, features::API, CONFIGURABLE),
        (sse::FACTORY, SSE_BUILDER, ""),
        (sse::LIVE, SOURCE, ""),
        (
            sse::EVENT,
            "jakarta/ws/rs/sse/InboundSseEvent",
            "jakarta/ws/rs/sse/SseEvent",
        ),
        (FACTORY, BUILDER, CONFIGURABLE),
        (LIVE, CLIENT, CONFIGURABLE),
        (WEB, TARGET, CONFIGURABLE),
        (SETTINGS, CONFIG, ""),
        (PENDING, REQUEST, "jakarta/ws/rs/client/SyncInvoker"),
        (CALL, INVOCATION, ""),
        (interceptors::IN, interceptors::IN_API, interceptors::COMMON),
        (
            interceptors::OUT,
            interceptors::OUT_API,
            interceptors::COMMON,
        ),
        (filters::IN, filters::REQ_API, ""),
        (filters::OUT, filters::RES_API, ""),
    ] {
        let mut methods: Vec<Entry> = api
            .iter()
            .filter(|i| i.owner == base || i.owner == extra)
            .flat_map(|i| &i.methods)
            .filter(|m| m.access & ABSTRACT != 0)
            .map(|m| Entry {
                access: 1,
                name: m.name,
                descriptor: m.descriptor,
                exceptions: m.exceptions.clone(),
                signature: None,
            })
            .collect();
        if owner == SETTINGS {
            for (name, descriptor) in [
                ("partProviders", part::providers::FACTORY),
                ("readParts", multipart::READ),
                ("namedPart", multipart::NAMED),
                ("encodeParts", multipart::ENCODE),
                ("decodeParts", multipart::DECODE),
            ] {
                methods.push(Entry {
                    access: 9,
                    name,
                    descriptor,
                    exceptions: vec![],
                    signature: None,
                });
            }
            for name in ["findReader", "findWriter"] {
                methods.push(Entry {
                    access: 9,
                    name,
                    descriptor: bodies::SIG,
                    exceptions: vec![],
                    signature: None,
                });
            }
            methods.push(Entry {
                access: 9,
                name: "activate",
                descriptor: features::SIG,
                exceptions: vec![],
                signature: None,
            });
            methods.push(Entry {
                access: 9,
                name: "bind",
                descriptor: registry::SIG,
                exceptions: vec![],
                signature: None,
            });
        }
        let parents = match owner {
            FACTORY | sse::FACTORY => vec![],
            sse::LIVE => {
                methods.push(Entry {
                    access: 1,
                    name: "run",
                    descriptor: "()V",
                    exceptions: vec![],
                    signature: None,
                });
                vec![base, "java/lang/Runnable"]
            }
            _ => vec![base],
        };
        api.push(Interface {
            owner,
            parents,
            access: 0x11,
            signature: None,
            methods,
        });
    }
}
pub(in crate::wasm::bytecode::rest) fn layout(owner: &str) -> Option<&'static [ValType]> {
    match owner {
        sse::FACTORY => Some(&[PAYLOAD, ValType::I64]),
        sse::LIVE => Some(&[
            PAYLOAD,
            ValType::I64,
            PAYLOAD,
            ValType::I32,
            PAYLOAD,
            PAYLOAD,
            PAYLOAD,
        ]),
        sse::EVENT => Some(&[PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, ValType::I64]),
        features::CONTEXT | asynchronous::ASYNC | asynchronous::REACTIVE => Some(&[PAYLOAD]),
        asynchronous::TASK => Some(&[PAYLOAD; 3]),
        FACTORY => Some(&[
            PAYLOAD,
            PAYLOAD,
            PAYLOAD,
            ValType::I32,
            ValType::I32,
            ValType::I32,
            PAYLOAD,
            PAYLOAD,
            PAYLOAD,
        ]),
        LIVE => Some(&[
            PAYLOAD,
            PAYLOAD,
            PAYLOAD,
            ValType::I32,
            ValType::I32,
            ValType::I32,
            PAYLOAD,
            PAYLOAD,
        ]),
        SETTINGS => Some(&[PAYLOAD; registry::LAST as usize + 1]),
        interceptors::IN | interceptors::OUT => Some(&[PAYLOAD; 10]),
        filters::IN => Some(&[PAYLOAD; 9]),
        filters::OUT => Some(&[PAYLOAD]),
        WEB => Some(&[PAYLOAD; 3]),
        PENDING => Some(&[PAYLOAD; 3]),
        CALL => Some(&[PAYLOAD; 5]),
        _ => None,
    }
}
fn v<R: Read + Seek>(o: &str, n: &str, d: &str, l: &mut Linker<R>) -> Result<W<'static>> {
    Ok(Call(virtual_call(builtin(o), n, d, l)?))
}
fn new<R: Read + Seek>(o: &str, l: &mut Linker<R>) -> W<'static> {
    StructNew(l.builtin_instance(builtin(o)))
}
fn check_open<R: Read + Seek>(l: &mut Linker<R>, c: &mut Code) {
    c.extend([
        cast(l.classes.load_builtin(builtin(LIVE))),
        StructGet {
            struct_type_index: l.classes.load_builtin(builtin(LIVE)),
            field_index: 5,
        },
        If(EMPTY),
    ]);
    throw(STATE, l, c);
    c.push(End);
}
// Initialize the builder once at discovery, avoiding a lazy initialization
// branch and a copy of the allocation code in each builder method.
pub(super) fn create<R: Read + Seek>(
    id: u32,
    temp: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let (map, init) = constructor(id, builtin("java/util/LinkedHashMap"), "()V", l)?;
    c.extend([
        StructNewDefault(map),
        LocalTee(temp),
        Call(init),
        LocalGet(temp),
    ]);
    c.extend(std::iter::repeat_n(NULL, registry::LAST as usize));
    c.extend([
        new(SETTINGS, l),
        NULL,
        NULL,
        I32Const(0),
        I32Const(0),
        I32Const(0),
        NULL,
        NULL,
        NULL,
        new(FACTORY, l),
    ]);
    Ok(())
}

fn config<R: Read + Seek>(id: u32, temp: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    // The argument on the stack is the source configuration.
    let (map, init) = constructor(id, builtin("java/util/LinkedHashMap"), "()V", l)?;
    c.extend([
        LocalSet(temp),
        StructNewDefault(map),
        LocalTee(temp + 1),
        Call(init),
        LocalGet(temp + 1),
        LocalGet(temp),
        v(CONFIG, "getProperties", "()Ljava/util/Map;", l)?,
        v(MAP, "putAll", "(Ljava/util/Map;)V", l)?,
        LocalGet(temp + 1),
    ]);
    let conf = l.classes.load_builtin(builtin(SETTINGS));
    for slot in 1..=registry::LAST {
        c.push(LocalGet(temp));
        l.type_test(conf, c);
        c.push(If(REF));
        field(conf, slot, temp, c);
        c.extend([Else, NULL, End]);
    }
    c.push(new(SETTINGS, l));
    Ok(())
}
fn settings<R: Read + Seek>(name: &str, id: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    match name {
        "getRuntimeType" => c.extend([
            literal("CLIENT", l),
            Call(static_call(
                id,
                builtin("jakarta/ws/rs/RuntimeType"),
                "valueOf",
                "(Ljava/lang/String;)Ljakarta/ws/rs/RuntimeType;",
                l,
            )?),
        ]),
        "getProperty" | "getProperties" | "getPropertyNames" | "hasProperty" => {
            field(id, 0, 0, c);
            match name {
                "getProperty" => c.extend([LocalGet(1), v(MAP, "get", GET, l)?]),
                "hasProperty" => c.extend([
                    LocalGet(1),
                    v(MAP, "containsKey", "(Ljava/lang/Object;)Z", l)?,
                ]),
                _ => {
                    c.push(Call(static_call(
                        id,
                        builtin("java/util/Collections"),
                        "unmodifiableMap",
                        "(Ljava/util/Map;)Ljava/util/Map;",
                        l,
                    )?));
                    if name == "getPropertyNames" {
                        c.push(v(MAP, "keySet", "()Ljava/util/Set;", l)?);
                    }
                }
            }
        }
        _ => throw(Builtin::UnsupportedOperationException, l, c),
    }
    Ok(())
}
pub(in crate::wasm::bytecode::rest) fn emit<R: Read + Seek>(
    owner: &str,
    name: &str,
    desc: &str,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    if matches!(owner, sse::FACTORY | sse::LIVE | sse::EVENT) {
        return sse::emit(owner, name, desc, id, l, c);
    }
    if matches!(owner, interceptors::IN | interceptors::OUT) {
        return interceptors::emit(owner == interceptors::IN, name, id, l, c);
    }
    if owner == asynchronous::TASK {
        return asynchronous::execute(id, l, c);
    }
    if matches!(owner, asynchronous::ASYNC | asynchronous::REACTIVE) {
        field(id, 0, 0, c);
        request::dispatch(name, desc, true, l, c)?;
        return Ok(vec![]);
    }
    if matches!(owner, filters::IN | filters::OUT) {
        return filters::emit(owner, name, desc, id, l, c);
    }
    if owner == SETTINGS {
        if name == "isEnabled" {
            return features::enabled(desc, id, l, c);
        }
        if name == "partProviders" {
            return part::providers::factory(id, l, c);
        }
        if name == "readParts" {
            return multipart::read(id, l, c);
        }
        if name == "namedPart" {
            return multipart::named(l, c);
        }
        if name == "encodeParts" {
            return multipart::encode(id, l, c);
        }
        if name == "decodeParts" {
            return multipart::decode(id, l, c);
        }
        if matches!(name, "findReader" | "findWriter") {
            return bodies::select(name == "findReader", id, l, c);
        }
        if name == "activate" {
            return features::activate(id, l, c);
        }
        if name == "bind" {
            return registry::bind(id, l, c);
        }
        if matches!(
            name,
            "getClasses" | "getInstances" | "getContracts" | "isRegistered"
        ) {
            return registry::lookup(name, desc, id, l, c);
        }
        settings(name, id, l, c)?;
        return Ok(vec![]);
    }
    if matches!(owner, CALL | PENDING) {
        return request::emit(owner, name, desc, id, l, c);
    }
    if owner == LIVE && name == "close" {
        put(id, 5, [I32Const(1)], c);
        transport::close(id, l, c)?;
        return Ok(vec![]);
    }
    if owner == LIVE {
        c.push(LocalGet(0));
        check_open(l, c);
    }
    if owner == WEB {
        field(id, 1, 0, c);
        check_open(l, c);
    }
    let args = desc.split(')').next().unwrap().matches(';').count() as u32;
    let mut count = 0;
    match name {
        "register" => return registry::invoke(desc, id, l, c),
        "getConfiguration" => field(id, 0, 0, c),
        "property" => {
            nonnull_with(1, INVALID, l, c);
            field(id, 0, 0, c);
            let conf = l.classes.load_builtin(builtin(SETTINGS));
            c.extend([
                cast(conf),
                StructGet {
                    struct_type_index: conf,
                    field_index: 0,
                },
                LocalSet(3),
                LocalGet(2),
                RefIsNull,
                If(REF),
                LocalGet(3),
                LocalGet(1),
                v(MAP, "remove", GET, l)?,
                Else,
                LocalGet(3),
                LocalGet(1),
                LocalGet(2),
                v(
                    MAP,
                    "put",
                    "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
                    l,
                )?,
                End,
                Drop,
                LocalGet(0),
            ]);
            count = 1;
        }
        "withConfig" => {
            nonnull_with(1, INVALID, l, c);
            // Complete the copy before replacing the current configuration.
            c.push(LocalGet(1));
            config(id, 2, l, c)?;
            c.extend([LocalSet(2), LocalGet(1)]);
            let conf = l.classes.load_builtin(builtin(SETTINGS));
            l.type_test(conf, c);
            c.extend([I32Eqz, If(EMPTY)]);
            registry::import(id, l, c)?;
            c.push(End);
            put(id, 0, [LocalGet(2)], c);
            c.push(LocalGet(0));
            count = 5;
        }
        "executorService" => {
            crate::wasm::bytecode::documents::nonnull(1, l, c);
            put(id, 8, [LocalGet(1)], c);
            c.push(LocalGet(0));
        }
        "keyStore" | "trustStore" => return stores::configure(id, name == "keyStore", l, c),
        "sslContext" | "hostnameVerifier" => {
            crate::wasm::bytecode::documents::nonnull(1, l, c);
            if name == "sslContext" {
                // A supplied context supersedes both previously configured stores.
                put(id, stores::KEYS, [NULL], c);
                put(id, stores::TRUST, [NULL], c);
            }
            put(
                id,
                if name == "sslContext" { 1 } else { 2 },
                [LocalGet(1)],
                c,
            );
            c.push(LocalGet(0));
        }
        "connectTimeout" | "readTimeout" => {
            nonnull_with(2, INVALID, l, c);
            c.extend([LocalGet(1), I64Const(0), I64LtS, If(EMPTY)]);
            throw(INVALID, l, c);
            c.extend([
                End,
                LocalGet(0),
                cast(id),
                LocalGet(2),
                LocalGet(1),
                v("java/util/concurrent/TimeUnit", "toMillis", "(J)J", l)?,
                I64Const(i32::MAX as i64),
                Call(static_call(
                    id,
                    builtin("java/lang/Math"),
                    "min",
                    "(JJ)J",
                    l,
                )?),
                I32WrapI64,
                StructSet {
                    struct_type_index: id,
                    field_index: if name == "connectTimeout" { 3 } else { 4 },
                },
                LocalGet(0),
            ]);
        }
        "build" => {
            count = 2;
            field(id, 0, 0, c);
            config(id, 1, l, c)?;
            c.push(LocalTee(1));
            features::prepare(id, l, c)?;
            c.push(LocalGet(1));
            for slot in 1..5 {
                field(id, slot, 0, c);
            }
            c.extend([I32Const(0), NULL]);
            field(id, 8, 0, c);
            c.push(new(LIVE, l));
        }
        "getHostnameVerifier" => field(id, 2, 0, c),
        "getSslContext" => {
            field(id, 1, 0, c);
            c.extend([
                LocalTee(1),
                RefIsNull,
                If(REF),
                Call(static_call(
                    id,
                    builtin("javax/net/ssl/SSLContext"),
                    "getDefault",
                    "()Ljavax/net/ssl/SSLContext;",
                    l,
                )?),
                Else,
                LocalGet(1),
                End,
            ]);
            count = 1;
        }
        "target" | "invocation" => {
            nonnull_with(1, INVALID, l, c);
            field(id, 0, 0, c);
            features::prepare(id, l, c)?;
            field(id, 0, 0, c);
            config(id, 2, l, c)?;
            c.extend([LocalGet(0), LocalGet(1)]);
            if desc.starts_with("(Ljakarta/ws/rs/core/UriBuilder;") {
                c.push(v(URI, "clone", "()Ljakarta/ws/rs/core/UriBuilder;", l)?);
            } else {
                if desc.starts_with("(Ljakarta/") {
                    c.push(v(
                        "jakarta/ws/rs/core/Link",
                        "getUri",
                        "()Ljava/net/URI;",
                        l,
                    )?);
                }
                let sig = if desc.starts_with("(Ljava/lang/String;") {
                    "(Ljava/lang/String;)Ljakarta/ws/rs/core/UriBuilder;"
                } else {
                    "(Ljava/net/URI;)Ljakarta/ws/rs/core/UriBuilder;"
                };
                c.push(Call(static_call(id, builtin(URI), "fromUri", sig, l)?));
            }
            c.push(new(WEB, l));
            if name == "invocation" {
                c.push(v(
                    TARGET,
                    "request",
                    "()Ljakarta/ws/rs/client/Invocation$Builder;",
                    l,
                )?);
            }
            count = 2;
        }
        "getUri" | "getUriBuilder" => {
            field(id, 2, 0, c);
            if name == "getUri" {
                let arr = l.classes.load("[Ljava/lang/Object;")?;
                c.extend([
                    I32Const(0),
                    l.new_array(arr),
                    v(URI, "build", "([Ljava/lang/Object;)Ljava/net/URI;", l)?,
                ]);
            } else {
                c.push(v(URI, "clone", "()Ljakarta/ws/rs/core/UriBuilder;", l)?);
            }
        }
        "request" => {
            field(id, 0, 0, c);
            features::prepare(id, l, c)?;
            c.extend([
                LocalGet(0),
                Call(static_call(
                    id,
                    builtin(RESPONSE),
                    "ok",
                    "()Ljakarta/ws/rs/core/Response$ResponseBuilder;",
                    l,
                )?),
                NULL,
                new(PENDING, l),
            ]);
            if args > 0 {
                c.extend([LocalGet(1), v(REQUEST, "accept", desc, l)?]);
            }
        }
        _ if owner == WEB && name != "register" => {
            let args = args + u32::from(desc.contains(";Z)"));
            let tmp = args + 1;
            field(id, 0, 0, c);
            config(id, tmp, l, c)?;
            field(id, 1, 0, c);
            field(id, 2, 0, c);
            c.push(v(URI, "clone", "()Ljakarta/ws/rs/core/UriBuilder;", l)?);
            c.extend((1..=args).map(LocalGet));
            c.extend([v(URI, name, &desc.replace(TARGET, URI), l)?, new(WEB, l)]);
            count = 2;
        }
        _ => throw(Builtin::UnsupportedOperationException, l, c),
    }
    Ok(vec![PAYLOAD; count])
}
