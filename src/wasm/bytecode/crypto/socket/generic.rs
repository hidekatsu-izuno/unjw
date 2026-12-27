//! Typed options on the Classic Socket transport.

use super::*;
use crate::wasm::{
    archive_runtime::nio_socket as abi,
    bytecode::{
        Value,
        boxing::Primitive,
        collections, concat,
        filesystem::path::channel::socket::option::{
            self, BOOLEAN_KEYS, EXTENDED_OPTION, EXTENDED_OWNER, KEY, OPTION_IMPL, OPTION_OWNER,
        },
        instant::static_call,
    },
};

pub(super) const SET: &str = "(Ljava/net/SocketOption;Ljava/lang/Object;)Ljava/net/Socket;";
pub(super) const SET_SERVER: &str =
    "(Ljava/net/SocketOption;Ljava/lang/Object;)Ljava/net/ServerSocket;";
pub(super) const GET: &str = "(Ljava/net/SocketOption;)Ljava/lang/Object;";
pub(super) const SUPPORTED: &str = "()Ljava/util/Set;";

pub(super) fn option<R: Read + Seek>(
    class: u32,
    set: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let server = linker.classes.builtin(class) == Some(Builtin::Crypto(ServerSocket));
    let key = 2 + u32::from(set);
    let boolean = key + 1;
    let value = key + 2;
    let status = key + 3;
    let handle = key + 4;
    let legacy = linker.classes.target_release() < 17;
    if !legacy {
        nonnull(1, linker, code);
    }
    code.extend([
        W::LocalGet(0),
        W::Call(virtual_call(
            Builtin::Crypto(if server { ServerSocket } else { Socket }),
            "isClosed",
            "()Z",
            linker,
        )?),
        W::If(BlockType::Empty),
    ]);
    throw_message(
        Builtin::Crypto(SocketException),
        if legacy {
            "Socket closed"
        } else {
            "Socket is closed"
        },
        linker,
        code,
    );
    code.push(W::End);

    field(class, 0, 0, code);
    code.extend([W::LocalTee(handle), W::RefIsNull, W::If(BlockType::Empty)]);
    unsupported(class, legacy, linker, code)?;
    code.push(W::End);
    load_key(linker, code);
    code.extend([W::LocalTee(key), W::I32Const(0), W::I32LtS]);
    mask(server, linker, code);
    code.extend([
        W::I32Const(1),
        W::LocalGet(key),
        W::I32Shl,
        W::I32And,
        W::I32Eqz,
        W::I32Or,
        W::If(BlockType::Empty),
    ]);
    unsupported(class, legacy, linker, code)?;
    code.push(W::End);
    code.extend([
        W::I32Const(1),
        W::LocalGet(key),
        W::I32Shl,
        W::I32Const(BOOLEAN_KEYS),
        W::I32And,
        W::LocalSet(boolean),
    ]);
    if set {
        code.extend([W::LocalGet(boolean), W::If(BlockType::Result(ValType::I32))]);
        unbox(class, Primitive::Boolean, legacy, linker, code)?;
        code.push(W::Else);
        unbox(class, Primitive::Int, legacy, linker, code)?;
        code.extend([W::End, W::LocalSet(value)]);
        validate(key, value, legacy, linker, code);
    }
    code.extend([
        W::LocalGet(handle),
        W::LocalGet(key),
        W::I32Const(i32::from(set)),
        W::LocalGet(value),
        W::Call(linker.import(Import::SocketGenericOption)),
        W::LocalTee(status),
        W::I32Const(-1),
        W::I32LtS,
        W::If(BlockType::Empty),
    ]);
    throw_message(
        Builtin::Crypto(SocketException),
        "Invalid argument (Error setting socket option)",
        linker,
        code,
    );
    code.push(W::End);
    if set {
        code.push(W::LocalGet(0));
    } else {
        code.extend([
            W::LocalGet(boolean),
            W::If(BlockType::Result(PAYLOAD)),
            W::LocalGet(status),
            W::Call(linker.wrapper_factory(Primitive::Boolean)),
            W::Else,
            W::LocalGet(status),
            W::Call(linker.wrapper_factory(Primitive::Int)),
            W::End,
        ]);
    }
    Ok(vec![
        ValType::I32,
        ValType::I32,
        ValType::I32,
        ValType::I32,
        EXTERN,
    ])
}

fn load_key<R: Read + Seek>(linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    for kind in [OPTION_IMPL, EXTENDED_OPTION] {
        let class = linker.classes.load_builtin(kind);
        code.extend([
            W::LocalGet(1),
            W::RefTestNonNull(HeapType::Concrete(class)),
            W::If(BlockType::Result(ValType::I32)),
        ]);
        field(class, KEY, 1, code);
        code.push(W::Else);
    }
    code.extend([W::I32Const(-1), W::End, W::End]);
}

fn validate<R: Read + Seek>(
    key: u32,
    value: u32,
    legacy: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    for (option, upper, comparison, message) in [
        (
            abi::RECEIVE_BUFFER,
            0,
            if legacy { W::I32LeS } else { W::I32LtS },
            "Invalid send/receive buffer size",
        ),
        (
            abi::SEND_BUFFER,
            0,
            if legacy { W::I32LeS } else { W::I32LtS },
            "Invalid send/receive buffer size",
        ),
        (abi::TRAFFIC_CLASS, 255, W::I32GtU, "Invalid IP_TOS value"),
    ] {
        code.extend([
            W::LocalGet(key),
            W::I32Const(option),
            W::I32Eq,
            W::LocalGet(value),
            W::I32Const(upper),
            comparison,
            W::I32And,
            W::If(BlockType::Empty),
        ]);
        if legacy {
            let message = if option == abi::TRAFFIC_CLASS {
                "Invalid argument (Error setting socket option)"
            } else {
                "bad parameter for SO_SNDBUF or SO_RCVBUF"
            };
            throw_message(Builtin::Crypto(SocketException), message, linker, code);
        } else {
            throw_message(Builtin::IllegalArgumentException, message, linker, code);
        }
        code.push(W::End);
    }
    if !legacy {
        code.extend([
            W::LocalGet(key),
            W::I32Const(abi::LINGER),
            W::I32Eq,
            W::LocalGet(value),
            W::I32Const(65535),
            W::I32GtS,
            W::I32And,
            W::If(BlockType::Empty),
            W::I32Const(65535),
            W::LocalSet(value),
            W::End,
        ]);
    }
}

fn unbox<R: Read + Seek>(
    class: u32,
    kind: Primitive,
    legacy: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let wrapper = linker.classes.load_builtin(Builtin::Wrapper(kind));
    code.extend([
        W::LocalGet(2),
        W::RefTestNonNull(HeapType::Concrete(wrapper)),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    if legacy {
        throw_message(
            Builtin::Crypto(SocketException),
            if kind == Primitive::Boolean
                && linker.classes.builtin(class) == Some(Builtin::Crypto(ServerSocket))
            {
                "bad parameter for SO_REUSEADDR"
            } else {
                "bad parameter for SO_SNDBUF or SO_RCVBUF"
            },
            linker,
            code,
        );
    } else {
        dynamic_message(
            class,
            2,
            "Invalid value '",
            "'",
            Builtin::IllegalArgumentException,
            linker,
            code,
        )?;
    }
    code.push(W::End);
    field(wrapper, 0, 2, code);
    Ok(())
}

fn unsupported<R: Read + Seek>(
    class: u32,
    legacy: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    if legacy {
        throw_message(
            Builtin::UnsupportedOperationException,
            "unsupported option",
            linker,
            code,
        );
        Ok(())
    } else {
        dynamic_message(
            class,
            1,
            "'",
            "' not supported",
            Builtin::UnsupportedOperationException,
            linker,
            code,
        )
    }
}

fn dynamic_message<R: Read + Seek>(
    class: u32,
    local: u32,
    prefix: &str,
    suffix: &str,
    error: Builtin,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let to_string = static_call(
        class,
        Builtin::String,
        "valueOf",
        "(Ljava/lang/Object;)Ljava/lang/String;",
        linker,
    )?;
    let fields = exceptions::new_throwable(linker.exception(error), NULL, W::Nop, true);
    code.extend(fields[..2].iter().cloned());
    code.extend([
        W::Call(concat::word(prefix, linker)),
        W::LocalGet(local),
        W::Call(to_string),
        W::Call(concat::word(suffix, linker)),
        W::Call(linker.concatenate_strings(3)),
    ]);
    code.extend(fields.into_iter().skip(3));
    code.push(W::Throw(exceptions::TAG));
    Ok(())
}

fn throw_message<R: Read + Seek>(
    error: Builtin,
    message: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let message = W::Call(concat::word(message, linker));
    exceptions::throw_new_with_message(linker.exception(error), message, code);
}

fn mask<R: Read + Seek>(server: bool, linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    code.extend([
        NULL_HANDLE,
        W::I32Const(-1),
        W::I32Const(0),
        W::I32Const(0),
        W::Call(linker.import(Import::SocketGenericOption)),
    ]);
    if server {
        // The host reports TCP capabilities common to both endpoint kinds.
        let allowed = abi::SERVER_OPTIONS | (1 << abi::TRAFFIC_CLASS) | (1 << abi::QUICK_ACK);
        code.extend([W::I32Const(allowed), W::I32And]);
    }
}

pub(super) fn supported<R: Read + Seek>(
    server: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const SET: Builtin = Builtin::Collections(collections::Class::Set);
    const HASH_SET: Builtin = Builtin::Collections(collections::Class::HashSet);
    let class = linker.builtin_instance(HASH_SET);
    let cache = linker.builtin_global(
        if server {
            "java/net/ServerSocket/supportedOptions"
        } else {
            "java/net/Socket/supportedOptions"
        },
        Value::Ref(class),
    );
    let init = MethodRef {
        class: HASH_SET.name().into(),
        name: "<init>".into(),
        descriptor: "()V".into(),
    };
    let create = linker
        .construct(class, &init, class, class)?
        .expect("HashSet()");
    let add = virtual_call(SET, "add", "(Ljava/lang/Object;)Z", linker)?;
    code.extend([W::GlobalGet(cache), W::RefIsNull, W::If(BlockType::Empty)]);
    mask(server, linker, code);
    code.extend([
        W::LocalSet(1),
        W::Call(linker.initialize(class)),
        W::StructNewDefault(class),
        W::LocalTee(2),
        W::Call(create),
    ]);
    let release = linker.classes.target_release();
    for (owner, names, first) in [
        (OPTION_OWNER, option::names(release), 0),
        (
            EXTENDED_OWNER,
            option::extended_names(release),
            abi::QUICK_ACK,
        ),
    ] {
        if names.is_empty() {
            continue;
        }
        let owner_id = linker.classes.load_builtin(owner);
        code.push(W::Call(linker.initialize(owner_id)));
        for (key, name) in names.iter().enumerate() {
            let key = if owner == OPTION_OWNER {
                option::standard_key(key)
            } else {
                first + key as i32
            };
            let option = linker.object_constant(owner, name);
            code.extend([
                W::LocalGet(1),
                W::I32Const(1 << key),
                W::I32And,
                W::If(BlockType::Empty),
                W::LocalGet(2),
                W::GlobalGet(option.index),
                W::Call(add),
                W::Drop,
                W::End,
            ]);
        }
    }
    let freeze = MethodRef {
        class: "java/util/Collections".into(),
        name: "unmodifiableSet".into(),
        descriptor: "(Ljava/util/Set;)Ljava/util/Set;".into(),
    };
    code.extend([
        W::LocalGet(2),
        W::Call(linker.call(class, &freeze, false)?),
        W::GlobalSet(cache),
        W::End,
        W::GlobalGet(cache),
    ]);
    Ok(vec![ValType::I32, PAYLOAD])
}
