//! Invoke the application configurator around a single opening handshake.
//! Leave the HTTP transport in charge of routing and protocol headers.
use super::*;
use crate::wasm::bytecode::http::websocket::RESPONSE_HEADERS;

const POLICY: u32 = 10;
const RESPONSE: u32 = 11;
const ENTRY: u32 = 12;
const VALUES: u32 = 13;
const CONFIGURATOR: Builtin = B(ClientEndpointConfigConfigurator);
const HEADERS: Builtin = Builtin::Http(Http::Headers);

pub(super) fn before<R: Read + Seek>(
    class: u32,
    builder: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    const PROTOCOLS: u32 = 6;
    const REQUEST: u32 = 9; // Reused later for the listener.
    const MAP: Builtin = Builtin::Collections(Collection::Map);
    const LIST: Builtin = Builtin::Collections(Collection::List);
    const ENTRIES: u32 = 7;
    let (map, init) = constructor(
        class,
        Builtin::Collections(Collection::LinkedHashMap),
        "()V",
        l,
    )?;
    let protocol = concat::word("Sec-WebSocket-Protocol", l);
    let (list, copy) = constructor(
        class,
        Builtin::Collections(Collection::ArrayList),
        "(Ljava/util/Collection;)V",
        l,
    )?;
    let iter = Builtin::Collections(Collection::Iterator);
    let entry = Builtin::Collections(Collection::MapEntry);
    let next = virtual_call(iter, "next", "()Ljava/lang/Object;", l)?;
    let more = virtual_call(iter, "hasNext", "()Z", l)?;
    let transport = l.builtin_instance(Builtin::Http(Http::WebSocketBuilderImpl));
    let headers = l.builtin_instance(HEADERS);
    c.extend([
        LocalGet(2),
        Call(virtual_call(
            B(ClientEndpointConfig),
            "getPreferredSubprotocols",
            "()Ljava/util/List;",
            l,
        )?),
        LocalSet(PROTOCOLS),
        LocalGet(2),
        Call(virtual_call(
            B(ClientEndpointConfig),
            "getConfigurator",
            "()Ljakarta/websocket/ClientEndpointConfig$Configurator;",
            l,
        )?),
        LocalTee(POLICY),
        RefIsNull,
        I32Eqz,
        LocalGet(POLICY),
        RefTestNonNull(HeapType::Concrete(
            l.classes.load_builtin(B(DefaultConfigurator)),
        )),
        I32Eqz,
        I32And,
        If(E),
        StructNewDefault(map),
        LocalTee(REQUEST),
        Call(init),
        // A callback can edit the offer without changing the endpoint config.
        LocalGet(PROTOCOLS),
        Call(virtual_call(LIST, "isEmpty", "()Z", l)?),
        I32Eqz,
        If(E),
        StructNewDefault(list),
        LocalTee(VALUES),
        LocalGet(PROTOCOLS),
        Call(copy),
        LocalGet(REQUEST),
        Call(protocol),
        LocalGet(VALUES),
        Call(virtual_call(
            MAP,
            "put",
            "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
            l,
        )?),
        Drop,
        End,
        LocalGet(POLICY),
        LocalGet(REQUEST),
        Call(virtual_call(
            CONFIGURATOR,
            "beforeRequest",
            "(Ljava/util/Map;)V",
            l,
        )?),
        // Negotiate the final offer through the HTTP builder, never as a
        // second raw header. Its response check must use the same tokens.
        LocalGet(REQUEST),
        Call(protocol),
        Call(virtual_call(
            MAP,
            "remove",
            "(Ljava/lang/Object;)Ljava/lang/Object;",
            l,
        )?),
        LocalTee(PROTOCOLS),
        RefIsNull,
        If(E),
        Call(static_call(
            class,
            COLLECTIONS,
            "emptyList",
            "()Ljava/util/List;",
            l,
        )?),
        LocalSet(PROTOCOLS),
        End,
        LocalGet(REQUEST),
        Call(virtual_call(MAP, "entrySet", "()Ljava/util/Set;", l)?),
        Call(virtual_call(
            Builtin::Collections(Collection::Set),
            "iterator",
            "()Ljava/util/Iterator;",
            l,
        )?),
        LocalSet(ENTRIES),
        Block(E),
        Loop(E),
        LocalGet(ENTRIES),
        Call(more),
        I32Eqz,
        BrIf(1),
        LocalGet(ENTRIES),
        Call(next),
        LocalTee(ENTRY),
        Call(virtual_call(entry, "getValue", "()Ljava/lang/Object;", l)?),
        Call(virtual_call(
            Builtin::Collections(Collection::List),
            "iterator",
            "()Ljava/util/Iterator;",
            l,
        )?),
        LocalSet(VALUES),
        Block(E),
        Loop(E),
        LocalGet(VALUES),
        Call(more),
        I32Eqz,
        BrIf(1),
        LocalGet(builder),
        LocalGet(ENTRY),
        Call(virtual_call(entry, "getKey", "()Ljava/lang/Object;", l)?),
        LocalGet(VALUES),
        Call(next),
        Call(virtual_call(
            BUILDER,
            "header",
            "(Ljava/lang/String;Ljava/lang/String;)Ljava/net/http/WebSocket$Builder;",
            l,
        )?),
        Drop,
        Br(0),
        End,
        End,
        Br(0),
        End,
        End,
        LocalGet(builder),
        cast(transport),
        StructNewDefault(headers),
        LocalTee(RESPONSE),
        put(transport, RESPONSE_HEADERS),
        End,
    ]);
    Ok(())
}

pub(super) fn after<R: Read + Seek>(l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    c.extend([
        LocalGet(RESPONSE),
        RefIsNull,
        I32Eqz,
        If(E),
        LocalGet(POLICY),
        LocalGet(RESPONSE),
        Call(virtual_call(HEADERS, "map", "()Ljava/util/Map;", l)?),
        StructNew(l.builtin_instance(B(HandshakeHeaders))),
        Call(virtual_call(
            CONFIGURATOR,
            "afterResponse",
            "(Ljakarta/websocket/HandshakeResponse;)V",
            l,
        )?),
        End,
    ]);
    Ok(())
}
