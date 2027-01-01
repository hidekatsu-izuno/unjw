//! SyncFactory provider registry and the optimistic and XML synchronization providers.
use super::*;
const OPT: &str = "com.sun.rowset.providers.RIOptimisticProvider";
const XML: &str = "com.sun.rowset.providers.RIXMLProvider";
const FACTORY_ERROR: Builtin = Builtin::RowBase(FactoryError);
const RESOLVER: u32 = exceptions::THROWABLE_FIELDS.len() as u32 + 3;

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) struct Globals {
    factory: u32,
    registry: u32,
    logger: u32,
    jndi: u32,
}
fn globals<R: Read + Seek>(l: &mut Linker<R>) -> Globals {
    if let Some(v) = l.rowbase_globals {
        return v;
    }
    let mut slot = |name: &str| l.builtin_global(name, Value::Ref(0));
    let v = Globals {
        factory: slot("javax/sql/rowset/spi/SyncFactory/instance"),
        registry: slot("javax/sql/rowset/spi/SyncFactory/registry"),
        logger: slot("javax/sql/rowset/spi/SyncFactory/logger"),
        jndi: slot("javax/sql/rowset/spi/SyncFactory/context"),
    };
    l.rowbase_globals = Some(v);
    v
}
pub(super) fn emit<R: Read + Seek>(
    m: Method,
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let Method(kind, name, desc) = m;
    match kind {
        Factory => return factory(name, desc, class, l, c),
        FactoryError | ProviderError => {
            if name == "<init>" {
                let message = desc.contains("String");
                let parent = l.classes.load_builtin(ERROR);
                let method = MethodRef {
                    class: ERROR.name().into(),
                    name: "<init>".into(),
                    descriptor: if message { desc } else { "()V" }.into(),
                };
                let init = l
                    .construct(class, &method, parent, class)?
                    .expect("SQLException initializer");
                c.push(W::LocalGet(0));
                if message {
                    c.push(W::LocalGet(1))
                }
                c.push(W::Call(init));
            }
            if name == "getSyncResolver" {
                field(class, RESOLVER, 0, c);
                c.extend([W::RefIsNull, W::If(BlockType::Empty)]);
                set(
                    class,
                    RESOLVER,
                    W::StructNewDefault(l.builtin_instance(Builtin::RowBase(ResolverImpl))),
                    c,
                );
                c.push(W::End);
                field(class, RESOLVER, 0, c);
            } else if desc.contains("SyncResolver") {
                c.extend([W::LocalGet(1), W::RefIsNull, W::If(BlockType::Empty)]);
                throw(Builtin::IllegalArgumentException, l, c);
                c.push(W::End);
                set(class, RESOLVER, W::LocalGet(1), c);
            }
        }
        ResolverImpl if name == "getConflictValue" => {
            return conflict_value(desc.starts_with("(I"), class, l, c);
        }
        ResolverImpl if name == "setResolvedValue" => {
            if desc.starts_with("(I") {
                return super::super::rowset::resolve_conflict(class, l, c);
            }
            fail(ERROR, "Method not supported", l, c);
        }
        ResolverImpl => return resolver(name, class, l, c),
        ProviderImpl => match name {
            "getProviderID" => field(class, 0, 0, c),
            "getProviderGrade" => {
                c.push(W::I32Const(2));
                field(class, 1, 0, c);
                c.push(W::I32Sub)
            }
            "getVendor" => c.push(literal("Oracle Corporation", l)),
            "getVersion" => c.push(literal("1.0", l)),
            "getDataSourceLock" => c.push(W::I32Const(1)),
            "supportsUpdatableView" => c.push(W::I32Const(6)),
            "setDataSourceLock" => {
                c.extend([
                    W::LocalGet(1),
                    W::I32Const(1),
                    W::I32Ne,
                    W::If(BlockType::Empty),
                ]);
                fail(
                    Builtin::RowBase(ProviderError),
                    "Unsupported lock level",
                    l,
                    c,
                );
                c.push(W::End)
            }
            "getRowSetReader" => field(class, 2, 0, c),
            "getRowSetWriter" => field(class, 3, 0, c),
            _ => unreachable!(),
        },
        XmlReader | XmlWriter => match name {
            "<init>" | "readData" => {}
            "writeData" => c.push(W::I32Const(0)),
            "readXML" | "writeXML" => {
                let (method, signature) = if kind == XmlReader {
                    ("readXml", "(Ljava/io/Reader;)V")
                } else {
                    ("writeXml", "(Ljava/io/Writer;)V")
                };
                nonnull(1, l, c);
                c.extend([
                    W::LocalGet(1),
                    W::LocalGet(2),
                    W::Call(virtual_call(contract("javax/sql/rowset/WebRowSet"), method, signature, l)?),
                ]);
            }
            _ => unreachable!(),
        },
        Reader | Writer => fail(UNSUPPORTED, "No connected RowSet data source", l, c),
        _ => unreachable!(),
    }
    Ok(vec![])
}

pub(in crate::wasm::bytecode) fn current_snapshot<R: Read + Seek>(
    class: u32, array: u32, state: u32, index: u32, l: &mut Linker<R>, c: &mut Vec<W<'static>>,
) {
    field(class, SNAPSHOTS, 0, c);
    c.extend([W::LocalTee(state), W::RefIsNull]);
    reject("No current conflict", l, c);
    field(class, CONFLICT_CURSOR, 0, c);
    c.extend([
        W::I32Const(1), W::I32Sub, W::LocalTee(index),
        W::LocalGet(state), cast(array), W::ArrayLen, W::I32GeU,
    ]);
    reject("No current conflict", l, c);
    c.extend([
        W::LocalGet(state), cast(array), W::LocalGet(index), W::ArrayGet(array),
        W::LocalTee(state), W::RefIsNull,
    ]);
    reject("No unique matching row", l, c);
}

// Resolve against the captured column names and row numbers. The source
// CachedRowSet may already have been retried, reordered or closed.
fn conflict_value<R: Read + Seek>(
    indexed: bool,
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let array = l.classes.load("[Ljava/lang/Object;")?;
    // Insert failures have column metadata but no writable DB snapshot.
    // Validate the column before returning the reference provider's null.
    field(class, LABELS, 0, c);
    c.extend([W::LocalTee(2), W::RefIsNull]);
    reject("No current conflict", l, c);
    if indexed {
        c.extend([W::LocalGet(1), W::I32Const(1), W::I32Sub, W::LocalSet(4)]);
    } else {
        c.extend([W::LocalGet(1), W::RefIsNull]);
        reject("Invalid column name", l, c);
        c.push(W::Loop(BlockType::Empty));
    }
    c.extend([W::LocalGet(4), W::LocalGet(2), cast(array), W::ArrayLen, W::I32GeU]);
    reject("Invalid column", l, c);
    if !indexed {
        c.extend([W::LocalGet(1), W::LocalGet(2)]);
        c.extend([
            cast(array), W::LocalGet(4), W::ArrayGet(array),
            W::Call(virtual_call(Builtin::String, "equalsIgnoreCase", "(Ljava/lang/String;)Z", l)?),
            W::I32Eqz, W::If(BlockType::Empty),
            W::LocalGet(4), W::I32Const(1), W::I32Add, W::LocalSet(4),
            W::Br(1), W::End, W::End,
        ]);
    }
    c.extend([
        W::LocalGet(0),
        W::Call(virtual_call(contract("javax/sql/rowset/spi/SyncResolver"), "getStatus", "()I", l)?),
        W::I32Const(2), // SyncResolver.INSERT_ROW_CONFLICT
        W::I32Eq, W::If(BlockType::Empty), NIL, W::Return, W::End,
    ]);
    current_snapshot(class, array, 2, 3, l, c);
    c.extend([
        W::LocalGet(2), cast(array), W::I32Const(0), W::ArrayGet(array),
        cast(array), W::LocalGet(4), W::ArrayGet(array),
    ]);
    Ok(vec![PAYLOAD, INT, INT])
}

// The one-based cursor is 0 before the first row and length + 1 after the
// last. A zero byte skips unchanged rows and successful writes. Nonzero
// entries encode the SyncResolver status plus one.
fn resolver<R: Read + Seek>(
    name: &str,
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    match name {
        "getStatus" | "getRow" | "nextConflict" | "previousConflict" => {}
        _ => {
            throw(Builtin::UnsupportedOperationException, l, c);
            return Ok(vec![]);
        }
    }
    let bytes = l.classes.load("[B")?;
    let outside = if name == "getStatus" { 3 } else { 0 };
    field(class, CONFLICTS, 0, c);
    c.extend([
        W::LocalTee(1),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::I32Const(outside),
        W::Return,
        W::End,
        W::LocalGet(1),
        cast(bytes),
        W::ArrayLen,
        W::LocalSet(3),
    ]);
    field(class, CONFLICT_CURSOR, 0, c);
    c.push(W::LocalSet(2));
    let current = [
        W::LocalGet(1),
        cast(bytes),
        W::LocalGet(2),
        W::I32Const(1),
        W::I32Sub,
        W::ArrayGetU(bytes),
    ];
    if matches!(name, "getRow" | "getStatus") {
        c.extend([
            W::LocalGet(2),
            W::I32Const(1),
            W::I32Sub,
            W::LocalGet(3),
            W::I32LtU,
            W::If(BlockType::Result(INT)),
        ]);
        if name == "getStatus" {
            c.extend(current);
            c.extend([W::I32Const(1), W::I32Sub]);
        } else {
            c.push(W::LocalGet(2));
        }
        c.extend([W::Else, W::I32Const(outside), W::End]);
    } else {
        let forward = name == "nextConflict";
        // Repeating a move past the boundary must not move farther away.
        if forward {
            c.extend([W::LocalGet(3), W::I32Const(1), W::I32Add]);
        } else {
            c.push(W::I32Const(0));
        }
        c.extend([
            W::LocalSet(4),
            W::Block(BlockType::Empty),
            W::Loop(BlockType::Empty),
            W::LocalGet(2),
            W::LocalGet(4),
            W::I32Eq,
            W::BrIf(1),
            W::LocalGet(2),
            W::I32Const(if forward { 1 } else { -1 }),
            W::I32Add,
            W::LocalTee(2),
            W::LocalGet(4),
            W::I32Eq,
            W::BrIf(1),
        ]);
        c.extend(current);
        c.extend([W::I32Eqz, W::BrIf(0), W::End, W::End]);
        set(class, CONFLICT_CURSOR, W::LocalGet(2), c);
        c.extend([W::LocalGet(2), W::LocalGet(4), W::I32Ne]);
    }
    Ok(vec![PAYLOAD, INT, INT, INT])
}

fn provider<R: Read + Seek>(xml: bool, l: &mut Linker<R>, c: &mut Vec<W<'static>>) {
    c.extend([
        literal(if xml { XML } else { OPT }, l),
        W::I32Const(i32::from(xml)),
    ]);
    for kind in [Reader, Writer] {
        c.push(if xml {
            NIL
        } else {
            W::StructNewDefault(l.builtin_instance(Builtin::RowBase(kind)))
        })
    }
    c.push(W::StructNew(
        l.builtin_instance(Builtin::RowBase(ProviderImpl)),
    ));
}
// Consume the configured naming context once, after the built-in providers
// have been installed. Binding names need not match the provider IDs.
fn discover<R: Read + Seek>(
    g: Globals,
    put: u32,
    cursor: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let value = cursor + 1;
    let enumeration = contract("javax/naming/NamingEnumeration");
    let provider = Builtin::RowBase(Provider);
    c.extend([
        W::Block(BlockType::Empty),
        W::GlobalGet(g.jndi),
        W::RefIsNull,
        W::BrIf(0),
    ]);
    exceptions::open_catch(c);
    c.extend([
        W::GlobalGet(g.jndi),
        NIL,
        W::GlobalSet(g.jndi),
        literal("", l),
        W::Call(virtual_call(contract("javax/naming/Context"), "listBindings",
            "(Ljava/lang/String;)Ljavax/naming/NamingEnumeration;", l)?),
        W::LocalSet(cursor),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(cursor),
        W::Call(virtual_call(enumeration, "hasMore", "()Z", l)?),
        W::I32Eqz,
        W::BrIf(1),
        W::LocalGet(cursor),
        W::Call(virtual_call(enumeration, "next", "()Ljava/lang/Object;", l)?),
        W::Call(virtual_call(contract("javax/naming/Binding"), "getObject", "()Ljava/lang/Object;", l)?),
        W::LocalTee(value),
    ]);
    let ty = l.classes.load_builtin(provider);
    l.type_test(ty, c);
    c.extend([
        W::If(BlockType::Empty),
        W::GlobalGet(g.registry),
        W::LocalGet(value),
        W::Call(virtual_call(provider, "getProviderID", "()Ljava/lang/String;", l)?),
        W::LocalGet(value),
        W::Call(put),
        W::Drop,
        W::End,
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(cursor),
        W::Call(virtual_call(enumeration, "close", "()V", l)?),
        W::Br(2),
    ]);
    exceptions::close_catch(c);
    c.push(W::Drop);
    fail(FACTORY_ERROR, "Could not load JNDI providers", l, c);
    c.push(W::End);
    Ok(())
}

fn factory<R: Read + Seek>(
    name: &str,
    desc: &str,
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let g = globals(l);
    match name {
        "getSyncFactory" => {
            c.extend([
                W::GlobalGet(g.factory),
                W::RefIsNull,
                W::If(BlockType::Empty),
                W::StructNewDefault(l.builtin_instance(Builtin::RowBase(Factory))),
                W::GlobalSet(g.factory),
                W::End,
                W::GlobalGet(g.factory),
            ]);
            return Ok(vec![]);
        }
        "getLogger" => {
            c.extend([
                W::GlobalGet(g.logger),
                W::RefIsNull,
                W::If(BlockType::Empty),
            ]);
            fail(
                FACTORY_ERROR,
                "(SyncFactory) : No logger has been set",
                l,
                c,
            );
            c.extend([W::End, W::GlobalGet(g.logger)]);
            return Ok(vec![]);
        }
        "setLogger" | "setJNDIContext" => {
            c.extend([W::LocalGet(0), W::RefIsNull, W::If(BlockType::Empty)]);
            if name == "setLogger" {
                throw(Builtin::NullPointerException, l, c)
            } else {
                fail(FACTORY_ERROR, "Invalid JNDI context", l, c)
            }
            c.push(W::End);
            if desc.contains("Level;") {
                c.extend([
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::Call(virtual_call(
                        contract("java/util/logging/Logger"),
                        "setLevel",
                        "(Ljava/util/logging/Level;)V",
                        l,
                    )?),
                ])
            }
            l.publish_shared_object(0, c);
            c.extend([
                W::LocalGet(0),
                W::GlobalSet(if name == "setLogger" {
                    g.logger
                } else {
                    g.jndi
                }),
            ]);
            return Ok(vec![]);
        }
        _ => {}
    }
    let map = Builtin::Collections(Coll::LinkedHashMap);
    let (ty, init) = collections::constructor(class, map, "()V", l)?;
    let put = virtual_call(
        MAP,
        "put",
        "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
        l,
    )?;
    let local = u32::from(name != "getRegisteredProviders");
    c.extend([
        W::GlobalGet(g.registry),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::StructNewDefault(ty),
        W::LocalTee(local),
        W::Call(init),
        W::LocalGet(local),
        W::GlobalSet(g.registry),
    ]);
    for xml in [false, true] {
        c.extend([
            W::GlobalGet(g.registry),
            literal(if xml { XML } else { OPT }, l),
        ]);
        provider(xml, l, c);
        c.extend([W::Call(put), W::Drop])
    }
    c.push(W::End);
    let discover_providers = matches!(name, "getInstance" | "getRegisteredProviders");
    if discover_providers {
        discover(g, put, local, l, c)?;
    }
    match name {
        "getRegisteredProviders" => {
            c.extend([
                W::GlobalGet(g.registry),
                W::Call(virtual_call(MAP, "values", "()Ljava/util/Collection;", l)?),
                W::Call(static_call(
                    class,
                    Builtin::Collections(Coll::Collections),
                    "enumeration",
                    "(Ljava/util/Collection;)Ljava/util/Enumeration;",
                    l,
                )?),
            ]);
        }
        "registerProvider" => {
            nonnull(0, l, c);
            c.push(W::Block(BlockType::Empty));
            exceptions::open_catch(c);
            c.extend([
                W::LocalGet(0),
                W::Call(static_call(
                    class,
                    Builtin::Class,
                    "forName",
                    "(Ljava/lang/String;)Ljava/lang/Class;",
                    l,
                )?),
                W::Call(virtual_call(
                    Builtin::Class,
                    "newInstance",
                    "()Ljava/lang/Object;",
                    l,
                )?),
                W::LocalTee(local),
            ]);
            let base = l.classes.load_builtin(Builtin::RowBase(Provider));
            l.type_test(base, c);
            c.extend([W::I32Eqz, W::If(BlockType::Empty)]);
            fail(FACTORY_ERROR, "Invalid provider", l, c);
            c.extend([
                W::End,
                W::GlobalGet(g.registry),
                W::LocalGet(0),
                W::LocalGet(local),
                W::Call(put),
                W::Drop,
                W::Br(2),
            ]);
            exceptions::close_catch(c);
            c.push(W::Drop);
            fail(FACTORY_ERROR, "Could not register provider", l, c);
            c.push(W::End)
        }
        "unregisterProvider" => {
            nonnull(0, l, c);
            c.extend([
                W::GlobalGet(g.registry),
                W::LocalGet(0),
                W::Call(virtual_call(
                    MAP,
                    "remove",
                    "(Ljava/lang/Object;)Ljava/lang/Object;",
                    l,
                )?),
                W::Drop,
            ]);
        }
        "getInstance" => {
            c.extend([W::LocalGet(0), W::RefIsNull, W::If(BlockType::Empty)]);
            fail(FACTORY_ERROR, "The providerID cannot be null", l, c);
            c.extend([
                W::End,
                W::GlobalGet(g.registry),
                W::LocalGet(0),
                W::Call(virtual_call(
                    MAP,
                    "get",
                    "(Ljava/lang/Object;)Ljava/lang/Object;",
                    l,
                )?),
                W::LocalTee(local),
                W::RefIsNull,
                W::If(BlockType::Result(PAYLOAD)),
            ]);
            provider(false, l, c);
            c.extend([W::Else, W::LocalGet(local), W::End]);
        }
        _ => unreachable!(),
    }
    Ok(vec![PAYLOAD; if discover_providers { 2 } else { 1 }])
}
