//! Service-loaded InetAddress resolvers and their direct platform fallback.
use super::*;
use crate::wasm::bytecode::{collections, services, streams};
use Class::{BuiltinResolver, LookupPolicy, Resolver, ResolverConfigImpl, ResolverProvider};

pub(super) const LOOKUP: &str =
    "(Ljava/lang/String;Ljava/net/spi/InetAddressResolver$LookupPolicy;)Ljava/util/stream/Stream;";
pub(super) const REVERSE: &str = "([B)Ljava/lang/String;";
pub(super) const GET: &str =
    "(Ljava/net/spi/InetAddressResolverProvider$Configuration;)Ljava/net/spi/InetAddressResolver;";
const PROVIDER: Builtin = Builtin::Http(ResolverProvider);
const ITER: Builtin = Builtin::Collections(collections::Class::Iterator);
const INET: Builtin = Builtin::Http(InetAddress);

pub(super) fn enabled<R: Read + Seek>(linker: &Linker<R>) -> bool {
    linker.classes.target_release() >= 18 && linker.classes.declares_service(PROVIDER)
}

pub(super) fn policy<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    // Unknown bits are retained. Check the family before validating the requested order.
    for (mask, invalid, message) in [
        (3, 0, "No address type specified"),
        (12, 12, "Addresses order cannot be determined"),
        (5, 4, "Addresses order and type do not match"),
        (10, 8, "Addresses order and type do not match"),
    ] {
        code.extend([
            W::LocalGet(0),
            W::I32Const(mask),
            W::I32And,
            W::I32Const(invalid),
            W::I32Eq,
            W::If(BlockType::Empty),
        ]);
        exceptions::throw_new_with_message(
            linker.exception(Builtin::IllegalArgumentException),
            W::Call(concat::word(message, linker)),
            code,
        );
        code.push(W::End);
    }
    code.extend([W::LocalGet(0), W::StructNew(class)]);
}

pub(super) fn builtin<R: Read + Seek>(linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    let implementation = instance(BuiltinResolver, linker);
    let singleton = linker.builtin_global(
        "java/net/InetAddress/builtinResolver",
        Value::Ref(implementation),
    );
    crate::wasm::bytecode::resource::load_or_init_default(implementation, singleton, code);
}

pub(super) fn builtin_lookup<R: Read + Seek>(
    class: u32,
    bytes: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let locals = lookup::emit(bytes, true, linker, code)?;
    code.push(W::Call(static_call(
        class,
        Builtin::Streams(streams::Class::Stream),
        "of",
        "([Ljava/lang/Object;)Ljava/util/stream/Stream;",
        linker,
    )?));
    Ok(locals)
}

pub(super) fn builtin_reverse<R: Read + Seek>(
    bytes: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let chars = linker.classes.load("[C")?;
    nonnull(1, linker, code);
    code.extend([
        W::LocalGet(1),
        cast(bytes),
        empty_array(chars),
        W::Call(linker.import(Import::InetResolverReverse)),
        W::LocalTee(2),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    code.extend(exceptions::throw_new(
        linker.exception(Builtin::Crypto(crypto::Class::UnknownHostException)),
    ));
    code.extend([
        W::End,
        W::LocalGet(2),
        cast(chars),
        W::StructNew(linker.runtime_string()),
    ]);
    Ok(vec![PAYLOAD])
}

// Install the first provider once. Recursive lookups from its constructor and
// get() must use the platform resolver until the application resolver is ready.
fn current<R: Read + Seek>(
    cursor: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let owner = linker.classes.load_builtin(INET);
    let resolver = linker.classes.load_builtin(Builtin::Http(Resolver));
    let installed = linker.builtin_global("java/net/InetAddress/resolver", Value::Ref(resolver));
    let configuration = instance(ResolverConfigImpl, linker);
    code.extend([
        W::GlobalGet(installed),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    builtin(linker, code);
    code.extend([W::GlobalSet(installed), W::Block(BlockType::Empty)]);
    exceptions::open_catch(code);
    services::system_providers(owner, PROVIDER, linker, code)?;
    code.extend([
        W::LocalTee(cursor),
        W::Call(virtual_call(ITER, "hasNext", "()Z", linker)?),
        W::If(BlockType::Empty),
        W::LocalGet(cursor),
        W::Call(virtual_call(ITER, "next", "()Ljava/lang/Object;", linker)?),
        W::StructNewDefault(configuration),
        W::Call(virtual_call(PROVIDER, "get", GET, linker)?),
    ]);
    exceptions::check_nonnull(
        code,
        cursor,
        linker.exception(Builtin::NullPointerException),
    );
    code.extend([W::GlobalSet(installed), W::End, W::Br(2)]);
    exceptions::close_catch(code);
    code.extend([
        W::RefNull(NULL_REF),
        W::GlobalSet(installed),
        W::Throw(TAG),
        W::End,
        W::End,
        W::GlobalGet(installed),
    ]);
    Ok(())
}

pub(super) fn by_name<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let array = linker.classes.load("[Ljava/net/InetAddress;")?;
    code.extend([
        W::LocalGet(0),
        W::Call(static_call(class, INET, "getAllByName", ALL, linker)?),
        cast(array),
        W::I32Const(0),
        W::ArrayGet(array),
    ]);
    Ok(vec![])
}

pub(super) fn all<R: Read + Seek>(
    bytes: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let policy = instance(LookupPolicy, linker);
    let array = linker.classes.load("[Ljava/net/InetAddress;")?;
    let objects = linker.classes.load("[Ljava/lang/Object;")?;
    let inet = linker.classes.load_builtin(INET);
    // Reuse the host path's scratch slots after the provider bypass check.
    const POLICY: u32 = 2;
    const INDEX: u32 = 3;
    const SOURCE: u32 = 4;
    const OUTPUT: u32 = 5;
    const SIZE: u32 = 6;
    nullable_chars(0, linker, code)?;
    code.extend([
        W::Call(linker.import(Import::InetResolverPolicy)),
        W::LocalTee(POLICY),
        W::If(BlockType::Empty),
    ]);
    current(SOURCE, linker, code)?;
    code.extend([
        W::LocalGet(0),
        W::LocalGet(POLICY),
        W::StructNew(policy),
        W::Call(virtual_call(
            Builtin::Http(Resolver),
            "lookupByName",
            LOOKUP,
            linker,
        )?),
        W::Call(virtual_call(
            Builtin::Streams(streams::Class::Stream),
            "toArray",
            "()[Ljava/lang/Object;",
            linker,
        )?),
        W::LocalTee(SOURCE),
        cast(objects),
        W::ArrayLen,
        W::LocalTee(SIZE),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    exceptions::throw_new_with_message(
        linker.exception(Builtin::Crypto(crypto::Class::UnknownHostException)),
        W::LocalGet(0),
        code,
    );
    code.extend([
        W::End,
        W::LocalGet(SIZE),
        W::ArrayNewDefault(array),
        W::LocalSet(OUTPUT),
        W::Loop(BlockType::Empty),
        W::LocalGet(OUTPUT),
        cast(array),
        W::LocalGet(INDEX),
        W::LocalGet(SOURCE),
        cast(objects),
        W::LocalGet(INDEX),
        W::ArrayGet(objects),
        cast(inet),
        W::ArraySet(array),
        W::LocalGet(INDEX),
        W::I32Const(1),
        W::I32Add,
        W::LocalTee(INDEX),
        W::LocalGet(SIZE),
        W::I32LtU,
        W::BrIf(0),
        W::End,
        W::LocalGet(OUTPUT),
        W::Return,
        W::End,
    ]);
    lookup::emit(bytes, false, linker, code)
}

pub(super) fn reverse<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    const RESULT: u32 = 1;
    const ARRAY: u32 = 2;
    const INDEX: u32 = 3;
    let array = linker.classes.load("[Ljava/net/InetAddress;")?;
    current(ARRAY, linker, code)?;
    code.push(W::LocalSet(ARRAY));
    // A reverse response is trusted only if the forward lookup contains this address.
    code.push(W::Block(BlockType::Empty));
    exceptions::open_catch(code);
    code.extend([
        W::LocalGet(ARRAY),
        W::LocalGet(0),
        W::Call(virtual_call(INET, "getAddress", "()[B", linker)?),
        W::Call(virtual_call(
            Builtin::Http(Resolver),
            "lookupByAddress",
            REVERSE,
            linker,
        )?),
        W::LocalTee(RESULT),
        W::Call(static_call(class, INET, "getAllByName", ALL, linker)?),
        W::LocalSet(ARRAY),
        W::Loop(BlockType::Empty),
        W::LocalGet(0),
        W::LocalGet(ARRAY),
        cast(array),
        W::LocalGet(INDEX),
        W::ArrayGet(array),
        W::Call(virtual_call(
            INET,
            "equals",
            "(Ljava/lang/Object;)Z",
            linker,
        )?),
        W::BrIf(3),
        W::LocalGet(INDEX),
        W::I32Const(1),
        W::I32Add,
        W::LocalTee(INDEX),
        W::LocalGet(ARRAY),
        cast(array),
        W::ArrayLen,
        W::I32LtU,
        W::BrIf(0),
        W::End,
        W::RefNull(NULL_REF),
        W::Br(1),
    ]);
    exceptions::close_catch(code);
    code.extend([
        W::Drop,
        W::LocalGet(0),
        W::Call(virtual_call(INET, "getHostAddress", STRING, linker)?),
        W::LocalSet(RESULT),
        W::End,
        W::LocalGet(RESULT),
    ]);
    Ok(())
}
