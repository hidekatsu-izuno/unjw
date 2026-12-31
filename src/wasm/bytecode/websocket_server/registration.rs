//! Explicit ServerContainer registration from a deployed Servlet application.
use super::*;
use crate::wasm::{
    archive_runtime::{Import, websocket_routes as ws},
    bytecode::{collections::constructor, documents::cast, standard},
};
use W::*;

const REGISTERED: u32 = 6; // after the inherited WebSocketContainer fields
const DEPLOYMENT: Builtin = Builtin::WebSocket(websocket::Class::DeploymentException);

fn reject<R: Read + Seek>(l: &mut Linker<R>, c: &mut Code, message: &str) {
    exceptions::throw_new_with_message(l.exception(DEPLOYMENT), Call(concat::word(message, l)), c);
}

pub(super) fn add<R: Read + Seek>(
    class: u32,
    annotated: bool,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    const TY: u32 = 2;
    const ROUTE: u32 = 3;
    const STORED: u32 = 4;
    const STATUS: u32 = 5;
    let config = Builtin::WebSocketServer(ServerEndpointConfig);
    let chars = l.classes.load("[C")?;
    let string = l.runtime_string();
    nonnull(1, l, c);
    if annotated {
        // The application can explicitly register a class from a JAR excluded
        // from automatic discovery. Resolve it by Class identity, not by name.
        c.extend([LocalGet(1), LocalSet(TY), Block(BlockType::Result(PAYLOAD))]);
        for name in websocket::server_classes(l) {
            let Ok(path) = websocket::validate_server(&name, l) else {
                continue;
            };
            let Ok(id) = l.classes.load(&name) else {
                continue;
            };
            c.extend([
                LocalGet(TY),
                Call(l.class_mirror(id).1),
                RefEq,
                If(EMPTY),
                Call(concat::word(&path, l)),
                Br(1),
                End,
            ]);
        }
        reject(l, c, "Invalid @ServerEndpoint class");
        c.extend([End, LocalSet(ROUTE)]);
    } else {
        c.extend([
            LocalGet(1),
            Call(virtual_call(
                config,
                "getEndpointClass",
                "()Ljava/lang/Class;",
                l,
            )?),
            LocalSet(TY),
            LocalGet(1),
            Call(virtual_call(config, "getPath", TEXT, l)?),
            LocalSet(ROUTE),
            LocalGet(TY),
            RefIsNull,
            LocalGet(ROUTE),
            RefIsNull,
            I32Or,
            If(EMPTY),
        ]);
        reject(l, c, "Missing WebSocket endpoint class or path");
        c.push(End);
    }
    c.extend([
        I32Const(if annotated {
            ws::ADD_ANNOTATED
        } else {
            ws::ADD_CONFIG
        }),
        LocalGet(TY),
        Call(virtual_call(Builtin::Class, "getName", TEXT, l)?),
    ]);
    c.extend(standard::backing(string, chars));
    c.extend(standard::text(ROUTE, string, chars));
    c.extend([
        Call(l.import(Import::ServletWebSocketAdd)),
        LocalTee(STATUS),
        I32Const(ws::ALREADY_DEPLOYED),
        I32Eq,
        If(EMPTY),
    ]);
    c.extend(exceptions::throw_new(
        l.exception(Builtin::IllegalStateException),
    ));
    c.extend([End, LocalGet(STATUS), If(EMPTY)]);
    reject(l, c, "Invalid or conflicting WebSocket endpoint path");
    c.push(End);
    if !annotated {
        // Keep the actual configuration and its configurator in the guest.
        let (list, init) = constructor(class, Builtin::Collections(C::ArrayList), "()V", l)?;
        field(class, REGISTERED, 0, c);
        c.extend([
            LocalTee(STORED),
            RefIsNull,
            If(EMPTY),
            StructNewDefault(list),
            LocalTee(STORED),
            Call(init),
            LocalGet(0),
            cast(class),
            LocalGet(STORED),
            StructSet {
                struct_type_index: class,
                field_index: REGISTERED,
            },
            End,
            LocalGet(STORED),
            LocalGet(1),
            Call(virtual_call(L, "add", "(Ljava/lang/Object;)Z", l)?),
            Drop,
        ]);
    }
    Ok(vec![PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32])
}
