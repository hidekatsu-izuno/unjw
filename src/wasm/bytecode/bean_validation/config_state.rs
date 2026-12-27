//! Programmatic bootstrap settings visible to ValidationProvider callbacks.
//! Service defaults and XML are applied separately when building the factory.
use super::*;
use custom::metadata::collection;

const PROPERTIES: u32 = 7;
pub(super) const MAPPINGS: u32 = 8;
const TRAVERSABLE: u32 = 9;
pub(super) const RESOLVED_EXTRACTORS: u32 = 13;
const ADD: &str = "(Ljava/lang/Object;)Z";
const PUT: &str = "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;";

pub(super) fn emit<R: Read + Seek>(
    class: u32,
    code: u8,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    match code {
        0 => {
            let info = l.builtin_instance(B(BootstrapInfoImpl));
            field(class, 0, 0, c);
            c.extend([
                cast(info),
                W::StructGet {
                    struct_type_index: info,
                    field_index: 0,
                },
            ]);
        }
        1 | 4..=7 => {
            // A forwarding provider must see the services selected for the
            // current factory, including those instantiated from XML.
            let (configured, resolved) = match code {
                1 => (6, 8),
                4 => (4, 5),
                5 => (TRAVERSABLE, 10),
                6 => (3, 4),
                7 => (2, 3),
                _ => unreachable!(),
            };
            field(class, bootstrap::ACTIVE_FACTORY, 0, c);
            c.extend([
                W::LocalTee(1),
                W::RefIsNull,
                W::If(BlockType::Result(PAYLOAD)),
            ]);
            field(class, configured, 0, c);
            c.push(W::Else);
            field(l.builtin_instance(B(BuiltinFactory)), resolved, 1, c);
            c.push(W::End);
            return Ok(vec![PAYLOAD]);
        }
        2 => {
            // Snapshot membership only. The caller still owns the streams.
            collection(J(C::LinkedHashSet), 1, l, c)?;
            field(class, MAPPINGS, 0, c);
            c.extend([
                W::LocalTee(2),
                W::RefIsNull,
                W::I32Eqz,
                W::If(EMPTY),
                W::LocalGet(1),
                W::LocalGet(2),
                W::Call(virtual_call(
                    J(C::Set),
                    "addAll",
                    "(Ljava/util/Collection;)Z",
                    l,
                )?),
                W::Drop,
                W::End,
            ]);
            bootstrap::add_xml(class, l, c)?;
            c.push(W::LocalGet(1));
            freeze_set(class, l, c)?;
            return Ok(vec![PAYLOAD; 3]);
        }
        8 => return properties(class, l, c),
        3 => return extractors(class, l, c),
        9 => {
            // Null removes the programmatic override, exposing any XML default.
            nonnull_with(1, ILLEGAL, l, c);
            c.extend([W::LocalGet(2), W::RefIsNull, W::If(EMPTY)]);
            field(class, PROPERTIES, 0, c);
            c.extend([
                W::LocalTee(3),
                W::RefIsNull,
                W::I32Eqz,
                W::If(EMPTY),
                W::LocalGet(3),
                W::LocalGet(1),
                W::Call(virtual_call(
                    J(C::Map),
                    "remove",
                    "(Ljava/lang/Object;)Ljava/lang/Object;",
                    l,
                )?),
                W::Drop,
                W::End,
                W::LocalGet(0),
                W::Return,
                W::End,
            ]);
            ensure_collection(class, PROPERTIES, 3, l, c)?;
            c.extend([
                W::LocalGet(3),
                W::LocalGet(1),
                W::LocalGet(2),
                W::Call(virtual_call(J(C::Map), "put", PUT, l)?),
                W::Drop,
                W::LocalGet(0),
            ]);
            return Ok(vec![PAYLOAD]);
        }
        10 => {
            nonnull_with(1, ILLEGAL, l, c);
            ensure_collection(class, MAPPINGS, 2, l, c)?;
            // The SPI guarantees mark/reset. A markable stream retains
            // its identity and the caller continues to own its lifetime.
            let (buffer, init) = collections::constructor(
                class,
                Builtin::BufferedInputStream,
                "(Ljava/io/InputStream;)V",
                l,
            )?;
            c.extend([
                W::LocalGet(1),
                W::Call(virtual_call(
                    Builtin::InputStream,
                    "markSupported",
                    "()Z",
                    l,
                )?),
                W::I32Eqz,
                W::If(EMPTY),
                W::StructNewDefault(buffer),
                W::LocalTee(3),
                W::LocalGet(1),
                W::Call(init),
                W::LocalGet(3),
                W::LocalSet(1),
                W::End,
                W::LocalGet(2),
                W::LocalGet(1),
                W::Call(virtual_call(J(C::Set), "add", ADD, l)?),
                W::Drop,
                W::LocalGet(0),
            ]);
            return Ok(vec![PAYLOAD; 2]);
        }
        11 => c.extend([
            W::LocalGet(0),
            cast(class),
            W::LocalGet(1),
            W::StructSet {
                struct_type_index: class,
                field_index: TRAVERSABLE,
            },
            W::LocalGet(0),
        ]),
        _ => unreachable!(),
    }
    Ok(vec![])
}

// Bootstrap metadata returns a fresh XML map. Overlay API settings on
// that copy so ignoreXmlConfiguration and later edits cannot leak into
// previously returned snapshots or alter the bootstrap metadata.
fn properties<R: Read + Seek>(class: u32, l: &mut Linker<R>, c: &mut Code) -> Result<Vec<ValType>> {
    let xml = l.classes.has_validation_xml();
    if xml {
        field(class, 0, 0, c);
        let info = l.builtin_instance(B(BootstrapInfoImpl));
        c.extend([
            W::LocalTee(2),
            cast(info),
            W::StructGet {
                struct_type_index: info,
                field_index: 0,
            },
            W::I32Eqz,
            W::If(EMPTY),
            W::LocalGet(2),
            W::Call(virtual_call(
                B(BootstrapInfo),
                "getProperties",
                "()Ljava/util/Map;",
                l,
            )?),
            W::LocalSet(1),
            W::Else,
        ]);
    }
    collection(J(C::LinkedHashMap), 1, l, c)?;
    if xml {
        c.push(W::End);
    }
    field(class, PROPERTIES, 0, c);
    c.extend([
        W::LocalTee(2),
        W::RefIsNull,
        W::I32Eqz,
        W::If(EMPTY),
        W::LocalGet(1),
        W::LocalGet(2),
        W::Call(virtual_call(J(C::Map), "putAll", "(Ljava/util/Map;)V", l)?),
        W::End,
        W::LocalGet(1),
        W::Call(static_call(
            class,
            J(C::Collections),
            "unmodifiableMap",
            "(Ljava/util/Map;)Ljava/util/Map;",
            l,
        )?),
    ]);
    Ok(vec![PAYLOAD; 2])
}

fn ensure_collection<R: Read + Seek>(
    class: u32,
    slot: u32,
    local: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let ty = if slot == PROPERTIES {
        C::LinkedHashMap
    } else {
        C::LinkedHashSet
    };
    field(class, slot, 0, c);
    c.extend([W::LocalTee(local), W::RefIsNull, W::If(EMPTY)]);
    collection(J(ty), local, l, c)?;
    c.extend([
        W::LocalGet(0),
        cast(class),
        W::LocalGet(local),
        W::StructSet {
            struct_type_index: class,
            field_index: slot,
        },
        W::End,
    ]);
    Ok(())
}

fn freeze_set<R: Read + Seek>(class: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    c.push(W::Call(static_call(
        class,
        J(C::Collections),
        "unmodifiableSet",
        "(Ljava/util/Set;)Ljava/util/Set;",
        l,
    )?));
    Ok(())
}

// Snapshot the factory's effective extractors, one per container/type
// argument. Before bootstrap the provider has no resolved registrations.
fn extractors<R: Read + Seek>(class: u32, l: &mut Linker<R>, c: &mut Code) -> Result<Vec<ValType>> {
    let array = l.classes.load("[Ljava/lang/Object;")?;
    collection(J(C::LinkedHashSet), 1, l, c)?;
    field(class, RESOLVED_EXTRACTORS, 0, c);
    c.extend([
        W::LocalSet(2),
        W::Block(EMPTY),
        W::LocalGet(2),
        W::RefIsNull,
        W::BrIf(0),
        W::Loop(EMPTY),
        W::LocalGet(4),
        W::LocalGet(2),
        cast(array),
        W::ArrayLen,
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(2),
        cast(array),
        W::LocalGet(4),
        W::ArrayGet(array),
        W::LocalTee(3),
        W::RefIsNull,
        W::I32Eqz,
        W::If(EMPTY),
        W::LocalGet(1),
        W::LocalGet(3),
        W::Call(virtual_call(J(C::Set), "add", ADD, l)?),
        W::Drop,
        W::End,
        W::LocalGet(4),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(4),
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(1),
    ]);
    freeze_set(class, l, c)?;
    Ok(vec![PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32])
}
