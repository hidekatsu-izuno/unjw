//! Call Java authenticators between legacy HTTP response attempts.

use super::*;
use crate::wasm::bytecode::http::authentication::{AUTHENTICATE, CACHE};

const CONNECTION: Builtin = Builtin::HttpUrlConnection;
const AUTHENTICATOR: Builtin = Builtin::Http(http::Class::Authenticator);

pub(super) fn set<R: Read + Seek>(
    live: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    if !live {
        code.extend([
            W::Call(concat::word(
                "Supplying an authenticator is not supported by ",
                linker,
            )),
            W::LocalGet(0),
            W::Call(virtual_call(
                Builtin::Object,
                "getClass",
                "()Ljava/lang/Class;",
                linker,
            )?),
            W::Call(virtual_call(Builtin::Object, "toString", STRING, linker)?),
            W::Call(linker.concatenate_strings(2)),
            W::LocalSet(2),
        ]);
        exceptions::throw_new_with_message(
            linker.exception(Builtin::UnsupportedOperationException),
            W::LocalGet(2),
            code,
        );
        return Ok(());
    }
    number(op::AUTH_STARTED, W::I32Const(0), linker, code);
    code.extend([W::I32WrapI64, W::If(BlockType::Empty)]);
    let message = concat::word("Authenticator must be set before connecting", linker);
    exceptions::throw_new_with_message(
        linker.exception(Builtin::IllegalStateException),
        W::Call(message),
        code,
    );
    code.push(W::End);
    nonnull(1, linker, code);
    let class = linker.classes.load_builtin(CONNECTION);
    store(class, AUTH, W::LocalGet(1), code);
    Ok(())
}

fn load_cache<R: Read + Seek>(
    delegate: u32,
    cache: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let class = linker.classes.load_builtin(CONNECTION);
    let authenticator = linker.classes.load_builtin(AUTHENTICATOR);
    if linker.classes.target_release() >= 9 {
        field(class, AUTH, 0, code);
        code.extend([
            W::LocalTee(delegate),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
        ]);
        field(authenticator, CACHE, delegate, code);
        code.extend([W::LocalTee(cache), W::RefIsNull, W::If(BlockType::Empty)]);
        code.extend([
            W::LocalGet(delegate),
            cast(authenticator),
            W::Call(linker.import(Import::NewHttpUrlAuthCache)),
            W::LocalTee(cache),
            W::StructSet {
                struct_type_index: authenticator,
                field_index: CACHE,
            },
            W::End,
            W::End,
        ]);
    }
}

pub(super) fn prepare<R: Read + Seek>(
    delegate: u32,
    cache: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> [ValType; 2] {
    load_cache(delegate, cache, linker, code);
    native(linker, code);
    code.extend([
        W::LocalGet(cache),
        W::Call(linker.import(Import::PrepareHttpUrlAuth)),
    ]);
    [PAYLOAD, ValType::Ref(RefType::EXTERNREF)]
}

pub(super) fn authenticate<R: Read + Seek>(
    scratch: u32,
    tunnel: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<[ValType; 9]> {
    let delegate = scratch;
    let cache = scratch + 1;
    let realm = scratch + 2;
    let address = scratch + 3;
    let url = scratch + 4;
    let result = scratch + 5;
    let failure = scratch + 6;
    let proxy_host = scratch + 7;
    let socks = scratch + 8;
    let class = linker.classes.load_builtin(CONNECTION);
    let chars = linker.classes.load("[C")?;
    let string = linker.runtime_string();
    let release = linker.classes.target_release();
    load_cache(delegate, cache, linker, code);

    code.extend([W::Block(BlockType::Empty), W::Loop(BlockType::Empty)]);
    native(linker, code);
    code.push(W::LocalGet(cache));
    if tunnel {
        let bytes = linker.classes.load("[B")?;
        code.extend([
            W::I32Const(0),
            W::ArrayNewDefault(chars),
            W::I32Const(0),
            W::ArrayNewDefault(bytes),
            W::Call(linker.import(Import::HttpUrlTunnelChallenge)),
            W::LocalSet(address),
            W::LocalSet(realm),
            W::LocalTee(result),
            W::I32Const(0),
            W::I32LtS,
            W::If(BlockType::Empty),
        ]);
        ordinary::transport_error(result, linker, code)?;
        code.extend([W::End, W::LocalGet(result)]);
    } else {
        cookies::callback_inputs(class, true, linker, code)?;
        code.extend([
            W::Call(linker.import(Import::HttpUrlAuthWithCookieStreaming)),
            W::LocalSet(failure),
            W::LocalSet(address),
            W::LocalSet(realm),
            W::LocalGet(failure),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::LocalGet(failure),
            W::Throw(TAG),
            W::End,
        ]);
    }
    code.extend([
        W::LocalTee(result),
        W::I32Const(op::SOCKS_PASSWORD),
        W::I32Eq,
        W::LocalSet(socks),
        W::LocalGet(result),
        W::I32Eqz,
        W::BrIf(1),
        W::LocalGet(0),
        W::Call(virtual_call(
            Builtin::UrlConnection,
            "getURL",
            "()Ljava/net/URL;",
            linker,
        )?),
        W::LocalSet(url),
    ]);
    number(op::AUTH_PROXY_PORT, W::I32Const(0), linker, code);
    code.extend([
        W::I32WrapI64,
        W::LocalTee(result),
        W::I32Const(0),
        W::I32GeS,
        W::If(BlockType::Empty),
    ]);
    native(linker, code);
    code.extend([
        W::I32Const(op::AUTH_PROXY_HOST),
        W::RefNull(ARRAY_HEAP),
        W::RefNull(ARRAY_HEAP),
        W::I32Const(0),
        W::ArrayNewDefault(chars),
        W::Call(linker.import(Import::HttpUrlConnectionText)),
        W::LocalSet(proxy_host),
        W::Drop,
        W::Else,
        W::RefNull(NULL_REF),
        W::LocalSet(proxy_host),
        W::End,
        W::Block(BlockType::Empty),
    ]);
    exceptions::open_catch(code);
    let address_factory = linker.call(
        class,
        &MethodRef {
            class: http::Class::InetAddress.name().into(),
            name: "getByAddress".into(),
            descriptor: "([B)Ljava/net/InetAddress;".into(),
        },
        false,
    )?;
    {
        // SOCKS uses the global Authenticator host overload, with no URL
        // or HTTP scheme, even when the application set a connection delegate.
        let call = linker.call(class, &MethodRef {
            class: AUTHENTICATOR.name().into(),
            name: "requestPasswordAuthentication".into(),
            descriptor: "(Ljava/lang/String;Ljava/net/InetAddress;ILjava/lang/String;Ljava/lang/String;Ljava/lang/String;)Ljava/net/PasswordAuthentication;".into(),
        }, false)?;
        code.extend([W::LocalGet(socks), W::If(BlockType::Empty)]);
        ordinary::optional_text(proxy_host, chars, string, code);
        code.extend([
            W::LocalGet(address),
            W::RefIsNull,
            W::If(BlockType::Result(PAYLOAD)),
            W::RefNull(NULL_REF),
            W::Else,
            W::LocalGet(address),
            W::Call(address_factory),
            W::End,
            W::LocalGet(result),
            W::Call(concat::word("SOCKS5", linker)),
        ]);
        ordinary::optional_text(realm, chars, string, code);
        code.extend([
            W::RefNull(NULL_REF),
            W::Call(call),
            W::LocalSet(address),
            W::Br(3),
            W::End,
        ]);
    }
    if release >= 9 {
        code.push(W::LocalGet(delegate));
    }
    code.extend([
        W::LocalGet(proxy_host),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        W::LocalGet(url),
        W::Call(virtual_call(Builtin::Url, "getHost", STRING, linker)?),
        W::Else,
    ]);
    ordinary::optional_text(proxy_host, chars, string, code);
    code.extend([
        W::End,
        W::LocalGet(address),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        W::RefNull(NULL_REF),
        W::Else,
        W::LocalGet(address),
        W::Call(address_factory),
        W::End,
        W::LocalGet(proxy_host),
        W::RefIsNull,
        W::If(BlockType::Result(ValType::I32)),
        W::LocalGet(url),
        W::Call(virtual_call(Builtin::Url, "getPort", "()I", linker)?),
        W::LocalTee(result),
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Result(ValType::I32)),
        W::LocalGet(url),
        W::Call(virtual_call(Builtin::Url, "getDefaultPort", "()I", linker)?),
        W::Else,
        W::LocalGet(result),
        W::End,
        W::Else,
        W::LocalGet(result),
        W::End,
    ]);
    if tunnel {
        // The proxy protocol is HTTP even for an HTTPS destination.
        code.push(W::Call(concat::word("http", linker)));
    } else {
        code.extend([
            W::LocalGet(url),
            W::Call(virtual_call(Builtin::Url, "getProtocol", STRING, linker)?),
        ]);
    }
    ordinary::optional_text(realm, chars, string, code);
    let proxy = linker.object_constant(Builtin::Http(http::Class::RequestorType), "PROXY");
    let requestor = linker.object_constant(Builtin::Http(http::Class::RequestorType), "SERVER");
    code.extend([
        W::Call(concat::word("basic", linker)),
        W::LocalGet(url),
        W::Call(linker.initialize(requestor.owner)),
        W::LocalGet(proxy_host),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        W::GlobalGet(requestor.index),
        W::Else,
        W::GlobalGet(proxy.index),
        W::End,
    ]);
    let call = linker.call(
        class,
        &MethodRef {
            class: AUTHENTICATOR.name().into(),
            name: "requestPasswordAuthentication".into(),
            descriptor: if release >= 9 {
                format!("(Ljava/net/Authenticator;{}", &AUTHENTICATE[1..])
            } else {
                AUTHENTICATE.to_owned()
            },
        },
        false,
    )?;
    code.extend([W::Call(call), W::LocalSet(address), W::Br(2)]);
    exceptions::close_catch(code);
    // A thrown callback cancels SOCKS negotiation. Only an ordinary
    // null return may use the guest's default username.
    code.extend([
        W::LocalSet(realm),
        W::LocalGet(socks),
        W::If(BlockType::Empty),
    ]);
    number(op::CANCEL_SOCKS_AUTH, W::I32Const(0), linker, code);
    code.extend([W::Drop, W::Else]);
    native(linker, code);
    code.extend([
        W::RefNull(NULL_REF),
        W::Call(linker.import(Import::HttpUrlAuthRetry)),
        W::Drop,
        W::End,
        W::LocalGet(realm),
        W::Throw(TAG),
        W::End,
    ]);
    native(linker, code);
    code.extend([
        W::LocalGet(address),
        W::Call(linker.import(Import::HttpUrlAuthRetry)),
        W::BrIf(0),
    ]);
    if tunnel {
        // No origin connection exists if the authenticator declined.
        throw(Builtin::IOException, linker, code);
    }
    code.extend([W::End, W::End]);
    Ok([
        PAYLOAD,
        ValType::Ref(RefType::EXTERNREF),
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        ValType::I32,
        PAYLOAD,
        PAYLOAD,
        ValType::I32,
    ])
}
