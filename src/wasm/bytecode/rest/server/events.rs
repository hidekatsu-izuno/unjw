//! SSE context objects and outbound metadata are guest values. The host only
//! owns an HTTP body channel and a receipt for each submitted frame.
mod broadcast;
use super::*;
const OBSERVER: &str = "jakarta/ws/rs/sse/SseBroadcaster$UnjwObserver";
use crate::wasm::bytecode::documents::nonnull_with;
const SERVICE: &str = "jakarta/ws/rs/sse/Sse$Unjw";
const BUILDER: &str = "jakarta/ws/rs/sse/OutboundSseEvent$UnjwBuilder";
const VALUE: &str = "jakarta/ws/rs/sse/OutboundSseEvent$Unjw";
const API: &str = "jakarta/ws/rs/sse/OutboundSseEvent";
const SINK: &str = "jakarta/ws/rs/sse/SseEventSink$Unjw";
const RECEIPT: &str = "jakarta/ws/rs/sse/SseEventSink$UnjwReceipt";
const BASE: &str = "jakarta/ws/rs/sse/SseEvent";
const FAN: &str = "jakarta/ws/rs/sse/SseBroadcaster$Unjw";
const FUTURE: &str = "java/util/concurrent/CompletableFuture";

const TYPE: &str = "jakarta/ws/rs/core/GenericType";
const INVALID: Builtin = Builtin::IllegalArgumentException;

pub(in crate::wasm::bytecode::rest) fn register(api: &mut Vec<Interface>) {
    for (owner, base) in [
        (SERVICE, "jakarta/ws/rs/sse/Sse"),
        (BUILDER, "jakarta/ws/rs/sse/OutboundSseEvent$Builder"),
        (VALUE, API),
        (SINK, "jakarta/ws/rs/sse/SseEventSink"),
        (FAN, "jakarta/ws/rs/sse/SseBroadcaster"),
        (RECEIPT, "java/util/function/Supplier"),
        (OBSERVER, "java/util/function/BiConsumer"),
    ] {
        let mut methods: Vec<_> = api
            .iter()
            .filter(|i| i.owner == base || (owner == VALUE && i.owner == BASE))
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
        if owner == OBSERVER {
            methods.push(Entry {
                access: 1,
                name: "accept",
                descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)V",
                exceptions: vec![],
                signature: None,
            });
        }
        if owner == RECEIPT {
            methods.push(Entry {
                access: 1,
                name: "get",
                descriptor: OBJ,
                exceptions: vec![],
                signature: None,
            });
        }
        api.push(Interface {
            owner,
            parents: vec![base],
            access: 0x11,
            methods,
            signature: None,
        });
    }
}

pub(in crate::wasm::bytecode::rest) fn fields(owner: &str) -> Option<&'static [ValType]> {
    match owner {
        SERVICE => Some(&[]),
        OBSERVER => Some(&[PAYLOAD; 2]),
        SINK => Some(&[
            bindings::EXT,
            bindings::EXT,
            bindings::EXT,
            bindings::EXT,
            PAYLOAD,
        ]),
        RECEIPT => Some(&[bindings::EXT]),
        BUILDER | VALUE => Some(&[
            PAYLOAD,
            PAYLOAD,
            PAYLOAD,
            PAYLOAD,
            PAYLOAD,
            PAYLOAD,
            PAYLOAD,
            ValType::I64,
        ]),
        FAN => Some(&[PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32]),
        _ => None,
    }
}

fn store(id: u32, index: u32, instructions: impl IntoIterator<Item = W<'static>>, c: &mut Code) {
    c.extend([LocalGet(0), cast(id)]);
    c.extend(instructions);
    c.push(StructSet {
        struct_type_index: id,
        field_index: index,
    });
}
pub(super) fn bind<R: Read + Seek>(id: u32, l: &mut Linker<R>, c: &mut Code) {
    c.extend([
        LocalGet(9),
        I32Const(13),
        I32Eq,
        If(E),
        StructNewDefault(l.builtin_instance(builtin(SERVICE))),
        LocalSet(10),
        End,
        LocalGet(9),
        I32Const(14),
        I32Eq,
        If(E),
        // Repeated @Context parameters belong to the same response.
        LocalGet(17),
        RefIsNull,
        If(E),
        LocalGet(6),
        RefNull(wasm_encoder::RefType::EXTERNREF.heap_type),
    ]);
    let listener = l.classes.load_builtin(builtin(LISTEN));
    let socket = l.classes.load_builtin(builtin(SOCKET));
    field(id, 1, 0, c);
    c.extend([
        cast(listener),
        StructGet {
            struct_type_index: listener,
            field_index: 0,
        },
        LocalGet(1),
        RefIsNull,
        If(BlockType::Result(bindings::EXT)),
        RefNull(wasm_encoder::RefType::EXTERNREF.heap_type),
        Else,
    ]);
    field(socket, 0, 1, c);
    c.extend([
        End,
        NULL,
        StructNew(l.builtin_instance(builtin(SINK))),
        LocalSet(17),
        End,
        LocalGet(17),
        LocalSet(10),
        End,
    ]);
}
pub(in crate::wasm::bytecode) fn servlet_context<R: Read + Seek>(
    name: &str,
    l: &mut Linker<R>,
    c: &mut Code,
) {
    let response = l.classes.load_builtin(Builtin::Servlet(
        crate::wasm::bytecode::servlet::Class::ResponseImpl,
    ));
    match name {
        "restSse" => c.push(StructNewDefault(l.builtin_instance(builtin(SERVICE)))),
        "restEventSink" => {
            // A wrapper must see every body write. Reject it before invoking
            // the resource until deferred writes can run through it.
            c.push(LocalGet(0));
            l.type_test(response, c);
            c.extend([I32Eqz, If(E)]);
            throw(Builtin::UnsupportedOperationException, l, c);
            c.push(End);
            for _ in 0..4 {
                c.push(RefNull(wasm_encoder::RefType::EXTERNREF.heap_type));
            }
            c.extend([LocalGet(0), StructNew(l.builtin_instance(builtin(SINK)))]);
        }
        "restEventFinish" => start(l.builtin_instance(builtin(SINK)), 0, l, c),
        _ => unreachable!(),
    }
}

// Delay committing 200 until a send, an explicit close, or normal return.
// A resource can still reject the request before producing its first event.
fn start<R: Read + Seek>(sink: u32, local: u32, l: &mut Linker<R>, c: &mut Code) {
    if l.servlet_deployment().is_some() {
        let response = l.classes.load_builtin(Builtin::Servlet(
            crate::wasm::bytecode::servlet::Class::ResponseImpl,
        ));
        field(sink, 4, local, c);
        c.extend([RefIsNull, I32Eqz, If(E), LocalGet(local), cast(sink)]);
        field(sink, 4, local, c);
        c.extend([
            cast(response),
            StructGet {
                struct_type_index: response,
                field_index: 0,
            },
            Call(l.import(Import::ServletRestEventOpen)),
            StructSet {
                struct_type_index: sink,
                field_index: 1,
            },
            LocalGet(local),
            cast(sink),
            NULL,
            StructSet {
                struct_type_index: sink,
                field_index: 4,
            },
        ]);
        field(sink, 1, local, c);
        c.extend([RefIsNull, If(E)]);
        throw(Builtin::IllegalStateException, l, c);
        c.extend([End, End]);
    }
    field(sink, 0, local, c);
    c.extend([RefIsNull, I32Eqz, If(E), LocalGet(local), cast(sink)]);
    field(sink, 0, local, c);
    c.push(RefAsNonNull);
    field(sink, 2, local, c);
    field(sink, 3, local, c);
    c.extend([
        Call(l.import(Import::RestEventOpen)),
        StructSet {
            struct_type_index: sink,
            field_index: 1,
        },
    ]);
    for field_index in [0, 2, 3] {
        c.extend([
            LocalGet(local),
            cast(sink),
            RefNull(wasm_encoder::RefType::EXTERNREF.heap_type),
            StructSet {
                struct_type_index: sink,
                field_index,
            },
        ]);
    }
    c.push(End);
}

pub(super) fn finish<R: Read + Seek>(failed: bool, l: &mut Linker<R>, c: &mut Code) {
    let sink = l.builtin_instance(builtin(SINK));
    c.extend([LocalGet(17), RefIsNull, I32Eqz, If(E)]);
    if failed {
        // Do not send a second HTTP response once streaming has begun.
        field(sink, 1, 17, c);
        c.extend([RefIsNull, I32Eqz, If(E)]);
        field(sink, 1, 17, c);
        c.extend([
            RefAsNonNull,
            I32Const(1),
            Call(l.import(Import::RestEventControl)),
            Drop,
            I32Const(1),
            Return,
            End,
            LocalGet(17),
            cast(sink),
            RefNull(wasm_encoder::RefType::EXTERNREF.heap_type),
            StructSet {
                struct_type_index: sink,
                field_index: 0,
            },
        ]);
    } else {
        start(sink, 17, l, c);
        c.extend([I32Const(1), Return]);
    }
    c.push(End);
}

fn closed<R: Read + Seek>(id: u32, l: &mut Linker<R>, c: &mut Code) {
    field(id, 0, 0, c);
    c.push(RefIsNull);
    field(id, 4, 0, c);
    c.extend([RefIsNull, I32And, If(BlockType::Result(ValType::I32))]);
    field(id, 1, 0, c);
    c.extend([
        RefIsNull,
        If(BlockType::Result(ValType::I32)),
        I32Const(1),
        Else,
    ]);
    field(id, 1, 0, c);
    c.extend([
        RefAsNonNull,
        I32Const(0),
        Call(l.import(Import::RestEventControl)),
        End,
        Else,
        I32Const(0),
        End,
    ]);
}

pub(in crate::wasm::bytecode::rest) fn emit<R: Read + Seek>(
    owner: &str,
    name: &str,
    desc: &str,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    match (owner, name) {
        (SERVICE, "newBroadcaster") => return broadcast::create(id, l, c),
        (FAN, _) => return broadcast::emit(id, name, desc, l, c),
        (OBSERVER, _) => return broadcast::observe(id, l, c),
        (SERVICE, "newEventBuilder") => {
            c.extend([
                NULL,
                NULL,
                NULL,
                NULL,
                NULL,
                NULL,
                NULL,
                I64Const(-1),
                StructNew(l.builtin_instance(builtin(BUILDER))),
            ]);
        }
        (BUILDER, "build") => {
            field(id, 2, 0, c);
            c.push(RefIsNull);
            field(id, 3, 0, c);
            c.extend([RefIsNull, I32And, If(E)]);
            throw(Builtin::IllegalStateException, l, c);
            c.push(End);
            for i in 0..8 {
                field(id, i, 0, c);
            }
            c.push(StructNew(l.builtin_instance(builtin(VALUE))));
        }
        (BUILDER, "data") => {
            let slot = if desc.starts_with("(Ljava/lang/Object;)") {
                1
            } else {
                2
            };
            nonnull_with(slot, INVALID, l, c);
            store(id, 3, [LocalGet(slot)], c);
            if slot == 1 {
                store(
                    id,
                    4,
                    [
                        LocalGet(1),
                        v("java/lang/Object", "getClass", "()Ljava/lang/Class;", l)?,
                    ],
                    c,
                );
                field(id, 4, 0, c);
                c.push(LocalSet(1));
                store(id, 5, [LocalGet(1)], c);
            } else {
                nonnull_with(1, INVALID, l, c);
                if desc.contains("GenericType;") {
                    store(
                        id,
                        4,
                        [
                            LocalGet(1),
                            v(TYPE, "getRawType", "()Ljava/lang/Class;", l)?,
                        ],
                        c,
                    );
                    store(
                        id,
                        5,
                        [
                            LocalGet(1),
                            v(TYPE, "getType", "()Ljava/lang/reflect/Type;", l)?,
                        ],
                        c,
                    );
                } else {
                    for i in 4..=5 {
                        store(id, i, [LocalGet(1)], c);
                    }
                }
            }
            c.push(LocalGet(0));
        }
        (BUILDER, "reconnectDelay") => {
            store(
                id,
                7,
                [
                    LocalGet(1),
                    I64Const(0),
                    I64LtS,
                    If(BlockType::Result(ValType::I64)),
                    I64Const(-1),
                    Else,
                    LocalGet(1),
                    End,
                ],
                c,
            );
            c.push(LocalGet(0));
        }
        (BUILDER, _) => {
            let slot = match name {
                "id" => 0,
                "name" => 1,
                "comment" => 2,
                "mediaType" => 6,
                _ => anyhow::bail!("unknown SSE setter {name}"),
            };
            store(id, slot, [LocalGet(1)], c);
            c.push(LocalGet(0));
        }
        (VALUE, "isReconnectDelaySet") => {
            field(id, 7, 0, c);
            c.extend([I64Const(-1), I64Ne]);
        }
        (VALUE, _) => {
            let slot = match name {
                "getId" => 0,
                "getName" => 1,
                "getComment" => 2,
                "getData" => 3,
                "getType" => 4,
                "getGenericType" => 5,
                "getMediaType" => 6,
                "getReconnectDelay" => 7,
                _ => anyhow::bail!("unknown SSE getter {name}"),
            };
            field(id, slot, 0, c);
        }
        (SINK, "isClosed") => closed(id, l, c),
        (SINK, "close") => {
            start(id, 0, l, c);
            field(id, 1, 0, c);
            c.extend([RefIsNull, I32Eqz, If(E)]);
            field(id, 1, 0, c);
            c.extend([
                RefAsNonNull,
                I32Const(1),
                Call(l.import(Import::RestEventControl)),
                Drop,
                End,
            ]);
        }
        (SINK, "send") => return send(id, l, c),
        (RECEIPT, "get") => {
            field(id, 0, 0, c);
            c.extend([RefIsNull, If(E)]);
            throw(Builtin::IOException, l, c);
            c.push(End);
            field(id, 0, 0, c);
            c.extend([
                RefAsNonNull,
                I32Const(2),
                Call(l.import(Import::RestEventControl)),
                I32Eqz,
                If(E),
            ]);
            throw(Builtin::IOException, l, c);
            c.extend([End, NULL]);
        }
        _ => anyhow::bail!("unknown SSE operation {owner}.{name}"),
    }
    Ok(vec![])
}

fn send<R: Read + Seek>(id: u32, l: &mut Linker<R>, c: &mut Code) -> Result<Vec<ValType>> {
    closed(id, l, c);
    c.push(If(E));
    throw(Builtin::IllegalStateException, l, c);
    c.push(End);
    nonnull_with(1, INVALID, l, c);
    let array = l.classes.load("[Ljava/lang/Object;")?;
    // Slots 1..9 use the same layout as the EntityPart provider adapter.
    // Keep the actual event in slot 10 while its data is being written.
    ex::open_catch(c);
    c.extend([
        LocalGet(1),
        LocalTee(10),
        v(API, "getData", OBJ, l)?,
        LocalTee(1),
        RefIsNull,
        I32Eqz,
        If(E),
    ]);
    let providers = part::providers::servlet_writers(l);
    if providers {
        multivalued::header_map(id, 2, l, c)?;
        c.extend([
            LocalGet(10),
            v(API, "getType", "()Ljava/lang/Class;", l)?,
            LocalSet(3),
            LocalGet(10),
            v(API, "getGenericType", "()Ljava/lang/reflect/Type;", l)?,
            LocalSet(5),
            LocalGet(10),
            v(API, "getMediaType", "()Ljakarta/ws/rs/core/MediaType;", l)?,
            LocalTee(4),
            RefIsNull,
            If(E),
            lit("text/plain", l),
            Call(static_call(
                id,
                builtin("jakarta/ws/rs/core/MediaType"),
                "valueOf",
                "(Ljava/lang/String;)Ljakarta/ws/rs/core/MediaType;",
                l,
            )?),
            LocalSet(4),
            End,
        ]);
        part::providers::write_selected(id, true, l, c)?;
        c.push(End);
    }
    let bytes = l.classes.load("[B")?;
    c.push(LocalGet(1));
    l.type_test(bytes, c);
    let (text, init) = constructor(id, Builtin::String, "([BLjava/lang/String;)V", l)?;
    c.extend([
        If(E),
        StructNewDefault(text),
        LocalTee(11),
        LocalGet(1),
        lit("UTF-8", l),
        Call(init),
        LocalGet(11),
        LocalSet(1),
        Else,
        LocalGet(1),
        v("java/lang/Object", "toString", STR, l)?,
        LocalSet(1),
        End,
        End,
    ]);
    start(id, 0, l, c);
    field(id, 1, 0, c);
    c.push(RefAsNonNull);
    for getter in ["getId", "getName", "getComment"] {
        c.extend([LocalGet(10), v(BASE, getter, STR, l)?]);
    }
    c.extend([
        LocalGet(1),
        ArrayNewFixed {
            array_type_index: array,
            array_size: 4,
        },
        LocalGet(10),
        v(BASE, "getReconnectDelay", "()J", l)?,
        Call(l.import(Import::RestEventWrite)),
        StructNew(l.builtin_instance(builtin(RECEIPT))),
        Call(static_call(
            id,
            builtin(FUTURE),
            "supplyAsync",
            "(Ljava/util/function/Supplier;)Ljava/util/concurrent/CompletableFuture;",
            l,
        )?),
        Return,
    ]);
    ex::close_catch(c);
    let (future, new) = constructor(id, builtin(FUTURE), "()V", l)?;
    c.extend([
        LocalSet(2),
        StructNewDefault(future),
        LocalTee(3),
        Call(new),
        LocalGet(3),
        LocalGet(2),
        v(
            FUTURE,
            "completeExceptionally",
            "(Ljava/lang/Throwable;)Z",
            l,
        )?,
        Drop,
        LocalGet(3),
    ]);
    Ok(vec![PAYLOAD; 10])
}
