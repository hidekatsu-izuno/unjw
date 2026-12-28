//! Build JUL objects from the active LogManager properties.
use super::*;
use crate::wasm::bytecode::{
    Code,
    concat::word,
    documents::{virtual_call, virtual_call_from},
    exceptions::{self, PAYLOAD},
    instant::static_call,
};
use W::{Call, LocalGet as Get, LocalSet as Set, LocalTee as Tee};
use wasm_encoder::{BlockType, HeapType, RefType};
const E: BlockType = BlockType::Empty;
const MANAGER: Builtin = Builtin::Logging(Class::LogManager);
const HANDLER: Builtin = Builtin::Logging(Class::Handler);
const LOGGER: Builtin = Builtin::Logging(Class::Logger);
const CONSOLE: Builtin = Builtin::Logging(Class::ConsoleHandler);

fn property<R: Read + Seek>(
    class: u32,
    logger: Option<u32>,
    key: &str,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    c.push(Call(static_call(
        class,
        MANAGER,
        "getLogManager",
        "()Ljava/util/logging/LogManager;",
        l,
    )?));
    if let Some(slot) = logger {
        c.extend([
            Get(slot),
            Call(virtual_call(LOGGER, "getName", STRING, l)?),
            Call(word(key, l)),
            Call(l.concatenate_strings(2)),
        ]);
    } else {
        c.push(Call(word(key, l)));
    }
    c.push(Call(virtual_call(
        MANAGER,
        "getProperty",
        "(Ljava/lang/String;)Ljava/lang/String;",
        l,
    )?));
    Ok(())
}

fn attempt(c: &mut Code) {
    c.push(W::Block(E));
    exceptions::open_catch(c);
}

// A bad entry should not disable the other handlers. Propagate Errors.
fn finish<R: Read + Seek>(tmp: u32, l: &mut Linker<R>, c: &mut Code) {
    c.push(W::Br(2));
    exceptions::close_catch(c);
    c.push(Tee(tmp));
    let exception = l.exception(Builtin::Exception);
    l.type_test(exception, c);
    c.extend([
        W::I32Eqz,
        W::If(E),
        Get(tmp),
        W::Throw(exceptions::TAG),
        W::End,
        W::End,
    ]);
}

// All built-in concrete handlers must be considered even in a closed
// archive: the active configuration can change after compilation.
pub(super) fn handler_instance<R: Read + Seek>(
    class: u32,
    slot: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    instance(
        class,
        slot,
        HANDLER,
        &[
            CONSOLE,
            Builtin::Logging(Class::StreamHandler),
            Builtin::Logging(Class::FileHandler),
            Builtin::Logging(Class::MemoryHandler),
            Builtin::Logging(Class::SocketHandler),
        ],
        l,
        c,
    )
}

fn instance<R: Read + Seek>(
    class: u32,
    slot: u32,
    expected: Builtin,
    direct: &[Builtin],
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    for &kind in direct {
        let (ty, init) = collections::constructor(class, kind, "()V", l)?;
        c.extend([
            Get(slot),
            Call(word(&kind.name().replace('/', "."), l)),
            Call(l.string_equals()),
            W::If(E),
            W::StructNewDefault(ty),
            Tee(slot),
            Call(init),
            W::Else,
        ]);
    }
    // Avoid the entire reflective constructor dispatch if the archive
    // contains no possible user implementation, including indirect subclasses.
    // may_supply_spi keeps the dynamic path for open and split deployments.
    if l.classes.may_supply_spi(expected.name())
        || direct
            .iter()
            .any(|kind| l.classes.may_supply_spi(kind.name()))
    {
        // Retry only a missing handler class. Initialization and
        // constructor errors must not cause a second instantiation.
        if expected == HANDLER {
            c.extend([W::Block(BlockType::Result(PAYLOAD)), W::Block(BlockType::Result(PAYLOAD))]);
            exceptions::open_catch(c);
        }
        c.extend([
            Get(slot),
            W::I32Const(1),
            Call(static_call(
                class,
                Builtin::ClassLoader,
                "getSystemClassLoader",
                "()Ljava/lang/ClassLoader;",
                l,
            )?),
            Call(l.for_name_lookup()),
        ]);
        if expected == HANDLER {
            c.push(W::Br(3));
            exceptions::close_catch(c);
            let missing = l.exception(Builtin::ClassNotFoundException);
            c.extend([
                W::BrOnCast {
                    relative_depth: 0,
                    from_ref_type: RefType::EQREF,
                    to_ref_type: RefType { nullable: false, heap_type: HeapType::Concrete(missing) },
                },
                W::Throw(exceptions::TAG),
                W::End,
                W::Drop,
                Get(slot),
                W::I32Const(1),
                Call(l.current_thread()),
                Call(virtual_call(Builtin::Thread, "getContextClassLoader", "()Ljava/lang/ClassLoader;", l)?),
                Call(l.for_name_lookup()),
                W::End,
            ]);
        }
        c.extend([
            Call(virtual_call(
                Builtin::Class,
                "newInstance",
                "()Ljava/lang/Object;",
                l,
            )?),
            Set(slot),
        ]);
    } else {
        c.extend(exceptions::throw_new(
            l.exception(Builtin::ClassNotFoundException),
        ));
    }
    for _ in direct {
        c.push(W::End);
    }
    c.push(Get(slot));
    let ty = l.classes.load_builtin(expected);
    l.type_test(ty, c);
    c.extend([W::I32Eqz, W::If(E)]);
    c.extend(exceptions::throw_new(
        l.exception(Builtin::ClassCastException),
    ));
    c.push(W::End);
    Ok(())
}

pub(super) fn console<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let stream = Builtin::Logging(Class::StreamHandler);
    handler::init_stream(class, l, c)?;
    for (key, method, desc) in [
        ("level", "setLevel", PUT_LEVEL),
        ("formatter", "setFormatter", formatter::SET_FORMATTER),
        ("filter", "setFilter", "(Ljava/util/logging/Filter;)V"),
        ("encoding", "setEncoding", "(Ljava/lang/String;)V"),
    ] {
        attempt(c);
        property(
            class,
            None,
            &format!("java.util.logging.ConsoleHandler.{key}"),
            l,
            c,
        )?;
        c.extend([
            W::BrOnNull(2),
            Call(virtual_call(Builtin::String, "trim", STRING, l)?),
            Set(1),
        ]);
        match key {
            "level" => c.extend([
                Get(1),
                Call(static_call(
                    class,
                    Builtin::LoggingLevel,
                    "parse",
                    "(Ljava/lang/String;)Ljava/util/logging/Level;",
                    l,
                )?),
                Set(1),
            ]),
            "formatter" => instance(
                class,
                1,
                Builtin::Logging(Class::Formatter),
                &[
                    Builtin::Logging(Class::SimpleFormatter),
                    Builtin::Logging(Class::XMLFormatter),
                ],
                l,
                c,
            )?,
            "filter" => instance(class, 1, Builtin::Logging(Class::Filter), &[], l, c)?,
            _ => {}
        }
        c.extend([
            Get(0),
            Get(1),
            Call(virtual_call(HANDLER, method, desc, l)?),
        ]);
        finish(1, l, c);
    }
    let (init, stderr) = l.standard_error();
    c.extend([
        Get(0),
        Call(init),
        W::GlobalGet(stderr),
        Call(virtual_call_from(
            class,
            stream,
            "setOutputStream",
            "(Ljava/io/OutputStream;)V",
            l,
        )?),
    ]);
    Ok(vec![PAYLOAD])
}

pub(super) fn handlers<R: Read + Seek>(
    class: u32,
    logger: u32,
    named: bool,
    tokens: u32,
    item: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    if named {
        c.push(W::Block(E));
        property(class, Some(logger), ".useParentHandlers", l, c)?;
        c.extend([
            W::BrOnNull(0),
            Call(virtual_call(Builtin::String, "trim", STRING, l)?),
            Set(item),
            Get(item),
            Call(word("false", l)),
            Call(virtual_call(
                Builtin::String,
                "equalsIgnoreCase",
                "(Ljava/lang/String;)Z",
                l,
            )?),
            Get(item),
            Call(word("0", l)),
            Call(l.string_equals()),
            W::I32Or,
            W::If(E),
            Get(logger),
            W::I32Const(0),
            Call(virtual_call(LOGGER, "setUseParentHandlers", "(Z)V", l)?),
            W::End,
            W::End,
        ]);
    }
    let kind = Builtin::Collections(collections::Class::StringTokenizer);
    let (ty, init) =
        collections::constructor(class, kind, "(Ljava/lang/String;Ljava/lang/String;)V", l)?;
    c.push(W::Block(E));
    property(
        class,
        named.then_some(logger),
        if named { ".handlers" } else { "handlers" },
        l,
        c,
    )?;
    c.extend([
        W::BrOnNull(0),
        Set(item),
        W::StructNewDefault(ty),
        Tee(tokens),
        Get(item),
        Call(word(", \t\n\r\x0c", l)),
        Call(init),
        W::Loop(E),
        Get(tokens),
        Call(virtual_call(kind, "hasMoreTokens", "()Z", l)?),
        W::I32Eqz,
        W::BrIf(1),
        Get(tokens),
        Call(virtual_call(kind, "nextToken", STRING, l)?),
        Set(item),
    ]);
    attempt(c);
    handler_instance(class, item, l, c)?;
    c.extend([
        Get(logger),
        Get(item),
        Call(virtual_call(
            LOGGER,
            "addHandler",
            "(Ljava/util/logging/Handler;)V",
            l,
        )?),
    ]);
    finish(item, l, c);
    c.extend([W::Br(0), W::End, W::End]);
    Ok(())
}
