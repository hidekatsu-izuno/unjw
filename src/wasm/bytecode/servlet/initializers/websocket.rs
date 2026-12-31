//! WSC 6.2. Only discovery is static. The application chooses endpoints
//! once at startup, before listeners can observe the deployment.
use super::{ClassSet, GuestInstance};
use crate::wasm::{
    archive_runtime::{Import, websocket_routes::SELECT_ANNOTATED},
    bytecode::{
        Value,
        collections::Class as C,
        documents::virtual_call,
        exceptions::{self, Builtin},
        link::Linker,
        standard, websocket,
        websocket_server::Class as Server,
    },
    http::WebSocketArchive,
};
use anyhow::{Context, Result};
use std::io::{Read, Seek};
use wasm_encoder::{BlockType::Empty, Instruction as W};

// Phase::Start scratch locals. ClassSet::emit uses local 4.
const INSTANCE: u32 = 0;
const ANNOTATED: u32 = 3;
const RESULT: u32 = 9;
const SET: Builtin = Builtin::Collections(C::Set);
const ITER: Builtin = Builtin::Collections(C::Iterator);
const SELECTOR: Builtin = Builtin::WebSocketServer(Server::ServerApplicationConfig);
const CONFIG: Builtin = Builtin::WebSocketServer(Server::ServerEndpointConfig);

fn mirror<R: Read + Seek>(l: &mut Linker<R>, name: &str) -> Result<u32> {
    let class = l
        .classes
        .load(name)
        .with_context(|| format!("WebSocket candidate {name}"))?;
    Ok(l.class_mirror(class).1)
}

fn literal<R: Read + Seek>(l: &mut Linker<R>, text: &str) -> W<'static> {
    W::Call(l.string_literal(&text.encode_utf16().collect::<Vec<_>>()).1)
}

pub(in crate::wasm::bytecode::servlet) fn startup<R: Read + Seek>(
    archives: Vec<WebSocketArchive>,
    l: &mut Linker<R>,
) -> Result<Vec<W<'static>>> {
    let mut code = Vec::new();
    if archives.is_empty() {
        return Ok(code);
    }
    let sets = ClassSet::new(l)?;
    let configs = l.global(Value::Ref(sets.class));
    let select = |name, linker: &mut Linker<R>| {
        virtual_call(SELECTOR, name, "(Ljava/util/Set;)Ljava/util/Set;", linker)
    };
    let config_call = select("getEndpointConfigs", l)?;
    let annotation_call = select("getAnnotatedEndpointClasses", l)?;
    let union = virtual_call(SET, "addAll", "(Ljava/util/Collection;)Z", l)?;
    sets.emit(&[], &mut code);
    code.push(W::GlobalSet(configs));
    sets.emit(&[], &mut code);
    code.push(W::LocalSet(ANNOTATED));
    for unit in archives.iter().filter(|a| !a.selectors.is_empty()) {
        let programmatic = unit
            .programmatic
            .iter()
            .map(|n| mirror(l, n))
            .collect::<Result<Vec<_>>>()?;
        let annotated = unit
            .annotated
            .iter()
            .map(|e| mirror(l, &e.class))
            .collect::<Result<Vec<_>>>()?;
        for name in &unit.selectors {
            let instance = GuestInstance::new(name, None, l)
                .with_context(|| format!("creating ServerApplicationConfig {name}"))?;
            instance.create(INSTANCE, &mut code);
            code.push(W::LocalSet(INSTANCE));
            for (candidates, callback, target) in [
                (&programmatic, config_call, W::GlobalGet(configs)),
                (&annotated, annotation_call, W::LocalGet(ANNOTATED)),
            ] {
                code.extend([target, W::LocalGet(INSTANCE)]);
                // A selector may modify or return its input set. Never give
                // another selector the same mutable object.
                sets.emit(candidates, &mut code);
                code.extend([W::Call(callback), W::Call(union), W::Drop]);
            }
        }
    }

    let remove = virtual_call(SET, "remove", "(Ljava/lang/Object;)Z", l)?;
    let chars = l.classes.load("[C")?;
    let string = l.runtime_string();
    let register = l.import(Import::ServletWebSocketRegister);
    let failure = l.exception(Builtin::IllegalArgumentException);
    for entry in archives.into_iter().flat_map(|a| a.annotated) {
        code.extend([
            W::LocalGet(ANNOTATED),
            W::Call(mirror(l, &entry.class)?),
            W::Call(remove),
            W::If(Empty),
        ]);
        // An invalid, excluded endpoint must not prevent deployment.
        if let Err(error) = websocket::validate_server(&entry.class, l) {
            exceptions::throw_new_with_message(
                failure,
                literal(l, &format!("{error:#}")),
                &mut code,
            );
        } else {
            code.push(W::I32Const(SELECT_ANNOTATED));
            for value in [&entry.class, &entry.path] {
                code.push(literal(l, value));
                code.extend(standard::backing(string, chars));
            }
            code.extend([W::Call(l.import(Import::ServletWebSocketAdd)), W::Drop]);
        }
        code.push(W::End);
    }
    code.extend([
        W::LocalGet(ANNOTATED),
        W::Call(virtual_call(SET, "isEmpty", "()Z", l)?),
        W::I32Eqz,
        W::If(Empty),
    ]);
    exceptions::throw_new_with_message(
        failure,
        literal(
            l,
            "ServerApplicationConfig returned an unknown annotated endpoint",
        ),
        &mut code,
    );
    code.push(W::End);

    // Keep selected configuration objects, including their user properties,
    // in the guest. Only route names and paths cross the host boundary.
    code.extend([
        W::GlobalGet(configs),
        W::Call(virtual_call(SET, "iterator", "()Ljava/util/Iterator;", l)?),
        W::LocalSet(RESULT),
        W::Block(Empty),
        W::Loop(Empty),
        W::LocalGet(RESULT),
        W::Call(virtual_call(ITER, "hasNext", "()Z", l)?),
        W::I32Eqz,
        W::BrIf(1),
        W::LocalGet(RESULT),
        W::Call(virtual_call(ITER, "next", "()Ljava/lang/Object;", l)?),
        W::LocalTee(INSTANCE),
        W::Call(virtual_call(
            CONFIG,
            "getEndpointClass",
            "()Ljava/lang/Class;",
            l,
        )?),
        W::Call(virtual_call(
            Builtin::Class,
            "getName",
            "()Ljava/lang/String;",
            l,
        )?),
    ]);
    code.extend(standard::backing(string, chars));
    code.extend([
        W::LocalGet(INSTANCE),
        W::Call(virtual_call(CONFIG, "getPath", "()Ljava/lang/String;", l)?),
    ]);
    code.extend(standard::backing(string, chars));
    code.extend([W::Call(register), W::Br(0), W::End, W::End]);
    Ok(code)
}
