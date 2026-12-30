//! Infer MessageHandler bindings from classfile signatures at conversion time.
use super::*;
use std::collections::BTreeMap;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Binding {
    slot: u32,
    delivery: i32,
    array: bool,
}

fn binding(ty: &str, partial: bool) -> Option<Binding> {
    let slot = match ty {
        "java/lang/String" => TEXT_HANDLER,
        "java/io/Reader" if !partial => TEXT_HANDLER,
        "java/io/InputStream" if !partial => BINARY_HANDLER,
        "[B" | "java/nio/ByteBuffer" => BINARY_HANDLER,
        "jakarta/websocket/PongMessage" if !partial => PONG_HANDLER,
        _ => return None,
    };
    Some(Binding {
        slot,
        delivery: if partial {
            PARTIAL_DELIVERY
        } else if matches!(ty, "java/io/Reader" | "java/io/InputStream") {
            STREAM_DELIVERY
        } else {
            0
        },
        array: matches!(ty, "[B" | "java/io/InputStream"),
    })
}

fn reject<R: Read + Seek>(l: &mut Linker<R>, c: &mut Code) {
    c.extend(exceptions::throw_new(
        l.exception(Builtin::IllegalStateException),
    ));
}

fn install<R: Read + Seek>(
    class: u32,
    handler: u32,
    bindings: &[Binding],
    decoded: Option<(u32, u32)>,
    l: &mut Linker<R>,
    c: &mut Code,
) {
    // Check every channel before mutating a session with a dual handler.
    for b in bindings {
        field(class, b.slot, 0, c);
        c.extend([RefIsNull, I32Eqz, If(E)]);
        reject(l, c);
        c.push(End);
    }
    if let Some((arg, call)) = decoded {
        // The decoded channel depends on the session configuration.
        // Tell registerDecoded which channel the partial handler needs.
        let reserved = bindings.first().map_or(-1, |b| b.slot as i32);
        c.extend([
            LocalGet(0),
            Call(l.class_mirror(arg).1),
            LocalGet(handler),
            I32Const(reserved),
            Call(call),
        ]);
    }
    for b in bindings {
        set(class, b.slot, LocalGet(handler), c);
        if b.slot == BINARY_HANDLER {
            set(class, BINARY_ARRAY, I32Const(i32::from(b.array)), c);
        }
        if b.slot != PONG_HANDLER {
            let flag = if b.slot == TEXT_HANDLER {
                TEXT_DELIVERY
            } else {
                BINARY_DELIVERY
            };
            set(class, flag, I32Const(b.delivery), c);
        }
    }
    c.push(Return);
}

pub(super) fn register<R: Read + Seek>(
    class: u32,
    desc: &str,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    nonnull(1, l, c);
    let custom = !index::plans(l).decoders.is_empty();
    let register = if custom {
        Some(session_call(
            "registerDecoded",
            "(Ljava/lang/Class;Ljakarta/websocket/MessageHandler;I)V",
            l,
        )?)
    } else {
        None
    };
    if desc.starts_with("(Ljava/lang/Class;") {
        nonnull(2, l, c);
        for ty in [
            "java/lang/String",
            "java/nio/ByteBuffer",
            "java/io/Reader",
            "java/io/InputStream",
            "[B",
            "jakarta/websocket/PongMessage",
        ] {
            let Some(b) = binding(ty, desc.contains("$Partial;")) else {
                continue;
            };
            let target = l.classes.load(ty)?;
            c.extend([LocalGet(1), Call(l.class_mirror(target).1), RefEq, If(E)]);
            install(class, 2, &[b], None, l, c);
            c.push(End);
        }
        if let Some(call) = register.filter(|_| desc.contains("$Whole;")) {
            c.extend([
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                I32Const(-1),
                Call(call),
            ]);
        } else {
            reject(l, c);
        }
        return Ok(vec![]);
    }
    // Emit one installation path per distinct combination of message types.
    let mut groups = BTreeMap::<(Vec<Binding>, Option<(u32, u32)>), Vec<u32>>::new();
    'candidate: for (name, contracts) in &index::plans(l).handlers {
        let Some(file) = l.classes.bean_file(name) else {
            continue;
        };
        if file.access & (ABSTRACT | crate::java::classfile::INTERFACE) != 0 {
            continue;
        }
        let mut bindings = Vec::new();
        let mut decoded = None;
        for &(contract, partial) in contracts {
            let Ok(arg) = l
                .classes
                .contract_argument(&file, contract.name(), "jakarta/websocket/")
            else {
                continue 'candidate;
            };
            if let Some(b) = binding(&arg, partial) {
                bindings.push(b);
            } else if !partial && let Some(call) = register {
                decoded = Some((l.classes.load(&arg)?, call));
            } else {
                continue 'candidate;
            }
        }
        if bindings.len() == 2 && bindings[0].slot == bindings[1].slot {
            continue;
        }
        groups
            .entry((bindings, decoded))
            .or_default()
            .push(l.classes.load(name)?);
    }
    if !groups.is_empty() {
        c.extend([
            LocalGet(1),
            Call(virtual_call(
                Builtin::Object,
                "getClass",
                "()Ljava/lang/Class;",
                l,
            )?),
            LocalSet(2),
        ]);
        for ((bindings, decoded), types) in groups {
            c.extend([Block(E), Block(E)]);
            for ty in types {
                c.extend([LocalGet(2), Call(l.class_mirror(ty).1), RefEq, BrIf(0)]);
            }
            c.extend([Br(1), End]);
            install(class, 1, &bindings, decoded, l, c);
            c.push(End);
        }
    }
    reject(l, c);
    Ok(vec![PAYLOAD])
}
