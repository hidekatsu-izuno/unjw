//! JRMP dynamic proxies. Resolve interface names only against archive types.
use super::*;
use wasm_encoder::HeapType;

pub(super) const TLS_FACTORY: Builtin =
    Builtin::Crypto(crate::wasm::bytecode::crypto::Class::SslRmiClient);
pub(super) const FACTORY: u32 = 1;
// UnicastRef2 format 0 is plain TCP and has no socket factory.
pub(super) const REF2: u32 = 3;

// Check the actual transport before exposing credentials or using a returned
// RMIConnection. Never trust getRefClass(), toString() or a factory subclass.
pub(in crate::wasm::bytecode::language::management) fn check_jmx_stub<R: Read + Seek>(
    caller: u32,
    stub: u32,
    expected: Builtin,
    scratch: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    fn reject<R: Read + Seek>(message: &str, l: &mut Linker<R>, c: &mut Vec<W<'static>>) {
        c.push(W::If(BlockType::Empty));
        exceptions::throw_new_with_message(
            l.exception(Builtin::SecurityException),
            W::Call(word(message, l)),
            c,
        );
        c.push(W::End);
    }
    let class = l.object_class_function();
    let expected_class = l.classes.load_builtin(expected);
    let handler = l.classes.load_builtin(builtin(Invocation));
    let network = l.classes.load_builtin(builtin(NetworkRef));
    let tls = l.classes.load_builtin(TLS_FACTORY);
    c.extend([
        W::LocalGet(stub),
        W::Call(class),
        W::Call(l.class_mirror(expected_class).1),
        W::RefEq,
        W::If(BlockType::Empty),
        W::LocalGet(stub),
        W::LocalSet(scratch),
        W::Else,
    ]);
    invocation::handler(stub, caller, l, c)?;
    c.extend([W::LocalTee(scratch), W::RefIsNull]);
    reject(
        &format!("Expecting a {} stub!", expected.name().replace('/', ".")),
        l,
        c,
    );
    c.extend([
        W::LocalGet(scratch),
        W::Call(class),
        W::Call(l.class_mirror(handler).1),
        W::RefEq,
        W::I32Eqz,
    ]);
    reject(
        "Expecting a dynamic proxy instance with a java.rmi.server.RemoteObjectInvocationHandler invocation handler!",
        l,
        c,
    );
    c.push(W::End);
    field(l.classes.load_builtin(builtin(RemoteObject)), 0, scratch, c);
    c.extend([
        W::LocalTee(scratch),
        W::RefTestNonNull(HeapType::Concrete(network)),
        W::I32Eqz,
    ]);
    const BAD_REF: &str = "Expecting a sun.rmi.server.UnicastRef2 remote reference in stub!";
    reject(BAD_REF, l, c);
    field(network, REF2, scratch, c);
    c.push(W::I32Eqz);
    reject(BAD_REF, l, c);
    field(network, FACTORY, scratch, c);
    c.extend([
        W::LocalTee(scratch),
        W::RefIsNull,
        W::If(BlockType::Result(I32)),
        W::I32Const(1),
        W::Else,
        W::LocalGet(scratch),
        W::Call(class),
        W::Call(l.class_mirror(tls).1),
        W::RefEq,
        W::I32Eqz,
        W::End,
    ]);
    reject(
        "Expecting a javax.rmi.ssl.SslRMIClientSocketFactory RMI client socket factory in stub!",
        l,
        c,
    );
    Ok(())
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Op {
    Invoke,
    Hash,
    Equal,
    Text,
    RefClass,
    Unsupported,
}

impl Op {
    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        l: &mut Linker<R>,
        c: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        match self {
            Self::Invoke => {
                legacy::invoke_method(class, true, l, c)?;
                return Ok(transfer::LOCALS.to_vec());
            }
            Self::Hash => {
                // ObjID.hashCode is the low word of the object number.
                let bytes = l.classes.load("[B")?;
                c.push(W::I32Const(0));
                for i in 4..8 {
                    c.extend([W::I32Const(8), W::I32Shl]);
                    field(class, 0, 0, c);
                    c.extend([cast(bytes), W::I32Const(i), W::ArrayGetU(bytes), W::I32Or]);
                }
            }
            Self::Equal => {
                c.extend([
                    W::LocalGet(1),
                    W::RefTestNonNull(HeapType::Concrete(class)),
                    W::If(BlockType::Result(I32)),
                ]);
                // Endpoint identity includes the client factory's class
                // and application-defined equality.
                field(class, FACTORY, 0, c);
                c.push(W::RefIsNull);
                field(class, FACTORY, 1, c);
                c.extend([
                    W::RefIsNull,
                    W::I32Ne,
                    W::If(BlockType::Empty),
                    W::I32Const(0),
                    W::Return,
                    W::End,
                ]);
                field(class, FACTORY, 0, c);
                c.extend([W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty)]);
                for receiver in [0, 1] {
                    field(class, FACTORY, receiver, c);
                    c.push(W::Call(l.object_class_function()));
                }
                c.extend([
                    W::RefEq,
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                    W::I32Const(0),
                    W::Return,
                    W::End,
                ]);
                field(class, FACTORY, 0, c);
                field(class, FACTORY, 1, c);
                c.extend([
                    W::Call(virtual_call(
                        Builtin::Object,
                        "equals",
                        "(Ljava/lang/Object;)Z",
                        l,
                    )?),
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                    W::I32Const(0),
                    W::Return,
                    W::End,
                    W::End,
                ]);
                field(class, 0, 0, c);
                field(class, 0, 1, c);
                c.extend([
                    W::Call(l.call(
                        class,
                        &MethodRef {
                            class: "java/util/Arrays".into(),
                            name: "equals".into(),
                            descriptor: "([B[B)Z".into(),
                        },
                        false,
                    )?),
                    W::Else,
                    W::I32Const(0),
                    W::End,
                ]);
            }
            Self::Text | Self::RefClass => {
                field(class, REF2, 0, c);
                c.extend([
                    W::I32Eqz,
                    W::If(BlockType::Result(PAYLOAD)),
                    W::Call(word("UnicastRef", l)),
                    W::Else,
                    W::Call(word("UnicastRef2", l)),
                    W::End,
                ]);
            }
            Self::Unsupported => documents::throw(builtin(MarshalException), l, c),
        }
        Ok(vec![])
    }
}

// Keep the host lease alive for exactly as long as the guest reference.
// A Java socket factory must never be bypassed by a plain TCP renewal.
fn register<R: Read + Seek>(
    local: u32,
    socket: u32,
    port: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let network = l.classes.load_builtin(builtin(NetworkRef));
    let global = l.object_constant(builtin(SocketFactory), "factory").index;
    let bytes = l.classes.load("[B")?;
    let chars = l.classes.load("[C")?;
    let tls = l.classes.load_builtin(TLS_FACTORY);
    let socket_ty = Builtin::Crypto(crate::wasm::bytecode::crypto::Class::Socket);
    let store = || W::StructSet {
        struct_type_index: network,
        field_index: 2,
    };
    c.extend([
        W::Block(BlockType::Empty),
        W::LocalGet(local),
        W::RefTestNonNull(HeapType::Concrete(network)),
        W::I32Eqz,
        W::BrIf(0),
    ]);
    field(network, 2, local, c);
    // A failed StreamProtocol renewal closes the worker's receiver.
    // Clear its old owner even when the replacement factory throws.
    c.extend([
        W::Call(l.import(Import::RmiDgcActive)),
        W::BrIf(0),
        W::LocalGet(local),
        cast(network),
        W::RefNull(wasm_encoder::RefType::EXTERNREF.heap_type),
        store(),
    ]);
    field(network, FACTORY, local, c);
    c.extend([
        W::LocalTee(socket),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::GlobalGet(global),
        W::LocalSet(socket),
        W::End,
        W::LocalGet(socket),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(local),
        cast(network),
    ]);
    field(network, 0, local, c);
    c.extend([
        cast(bytes),
        W::Call(l.import(Import::RmiDgcRegister)),
        store(),
        W::Br(1),
        W::End,
    ]);

    // Only the exact standard TLS factory shares leases by endpoint.
    // Subclasses may route connections or implement additional protocols.
    c.extend([
        W::LocalGet(socket),
        W::Call(l.object_class_function()),
        W::Call(l.class_mirror(tls).1),
        W::RefEq,
        W::If(BlockType::Empty),
        W::LocalGet(local),
        cast(network),
    ]);
    field(network, 0, local, c);
    c.extend([
        cast(bytes),
        W::RefNull(wasm_encoder::RefType::EXTERNREF.heap_type),
        W::Call(l.import(Import::RmiDgcTls)),
        store(),
    ]);
    field(network, 2, local, c);
    c.extend([W::RefIsNull, W::I32Eqz, W::BrIf(1), W::End]);

    exceptions::open_catch(c);
    c.push(W::LocalGet(socket));
    field(network, 0, local, c);
    c.extend([
        cast(bytes),
        W::I32Const(0),
        W::ArrayNewDefault(chars),
        W::Call(l.import(Import::RmiRefParts)),
        W::LocalSet(port),
        cast(chars),
        W::StructNew(l.runtime_string()),
        W::LocalGet(port),
        W::Call(virtual_call(
            builtin(ClientSockets),
            "createSocket",
            "(Ljava/lang/String;I)Ljava/net/Socket;",
            l,
        )?),
        W::LocalGet(socket),
        W::Call(l.object_class_function()),
        W::Call(l.class_mirror(tls).1),
        W::RefEq,
        W::LocalSet(port),
        W::LocalSet(socket),
        W::LocalGet(socket),
        W::RefIsNull,
        W::BrIf(2),
    ]);
    registry::prepare_transport(socket, l, c)?;
    c.extend([W::LocalGet(port), W::If(BlockType::Empty)]);
    for transport in [Import::RmiDgcTls, Import::RmiDgcStream] {
        c.extend([W::LocalGet(local), cast(network)]);
        field(network, 0, local, c);
        c.push(cast(bytes));
        field(l.classes.load_builtin(socket_ty), 0, socket, c);
        c.extend([W::Call(l.import(transport)), store()]);
        if transport == Import::RmiDgcTls {
            c.push(W::Else);
        }
    }
    c.push(W::End);
    // A successful StreamProtocol registration transfers the socket to
    // the renewal task. On failure the guest still owns it.
    field(network, 2, local, c);
    c.extend([
        W::RefIsNull,
        W::I32Eqz,
        W::BrIf(2),
        W::LocalGet(socket),
        W::Call(virtual_call(socket_ty, "close", EMPTY, l)?),
        W::Br(2),
    ]);
    exceptions::close_catch(c);
    // A failed DGC connection should still allow stub lookup. The next
    // invocation can retry registration before opening its own connection.
    c.extend([
        W::LocalTee(socket),
        W::RefTestNonNull(HeapType::Concrete(
            l.classes.load_builtin(Builtin::IOException),
        )),
        W::BrIf(0),
        W::LocalGet(socket),
        W::Throw(exceptions::TAG),
        W::End,
    ]);
    Ok(())
}

// Local 14 holds the caller for local calls and the response UID for JRMP.
const ACK_ID: u32 = transfer::CALLER;

fn connect<R: Read + Seek>(
    class: u32,
    socket: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<registry::Endpoint> {
    let bytes = l.classes.load("[B")?;
    let endpoint = registry::Endpoint {
        host: 8,
        tcp_port: 12,
        factory: 9,
        socket,
    };
    let chars = l.classes.load("[C")?;
    field(class, FACTORY, 0, c);
    c.extend([
        W::LocalSet(endpoint.factory),
        W::RefNull(crate::wasm::bytecode::link::NULL_REF),
        W::LocalSet(endpoint.socket),
    ]);
    field(class, 0, 0, c);
    c.extend([
        cast(bytes),
        W::I32Const(0),
        W::ArrayNewDefault(chars),
        W::Call(l.import(Import::RmiRefParts)),
        W::LocalSet(endpoint.tcp_port),
        W::LocalSet(endpoint.host),
    ]);
    endpoint.connect(class, chars, l, c)?;
    Ok(endpoint)
}

// Scratch slots from invoke_method are free after reading the result.
// Register every reference before releasing the server's temporary holds.
pub(super) fn finish_response<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    const LIST: u32 = 10;
    const ITEM: u32 = 11;
    let input = l.classes.load_builtin(builtin(NetworkInput));
    let network = l.classes.load_builtin(builtin(NetworkRef));
    let bytes = l.classes.load("[B")?;
    c.push(W::Block(BlockType::Empty));
    field(input, streams::INPUT_REFS, transfer::STREAM, c);
    c.extend([
        W::LocalTee(LIST),
        W::RefIsNull,
        W::BrIf(0),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(LIST),
        W::Call(virtual_call(streams::LIST, "size", "()I", l)?),
        W::LocalTee(12),
        W::I32Eqz,
        W::BrIf(1),
        W::LocalGet(LIST),
        W::LocalGet(12),
        W::I32Const(1),
        W::I32Sub,
        W::Call(virtual_call(
            streams::LIST,
            "remove",
            "(I)Ljava/lang/Object;",
            l,
        )?),
        W::LocalSet(ITEM),
    ]);
    register(ITEM, 8, 12, l, c)?;
    field(network, 2, ITEM, c);
    c.extend([
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(transfer::STREAM),
        cast(input),
        W::I32Const(0),
        W::StructSet {
            struct_type_index: input,
            field_index: streams::ACK_NEEDED,
        },
        W::End,
        W::Br(0),
        W::End,
        W::End,
    ]);
    field(input, streams::ACK_NEEDED, transfer::STREAM, c);
    c.extend([W::I32Eqz, W::BrIf(0)]);
    exceptions::open_catch(c);
    let endpoint = connect(class, LIST, l, c)?;
    field(class, 0, 0, c);
    c.push(cast(bytes));
    endpoint.handle(l, c);
    c.extend([
        W::LocalGet(ACK_ID),
        cast(bytes),
        W::Call(l.import(Import::RmiDgcAck)),
    ]);
    endpoint.close(l, c)?;
    c.push(W::Br(2));
    exceptions::close_catch(c);
    c.extend([
        W::LocalTee(ITEM),
        W::RefTestNonNull(HeapType::Concrete(
            l.classes.load_builtin(Builtin::IOException),
        )),
        W::BrIf(0),
        W::LocalGet(ITEM),
        W::Throw(exceptions::TAG),
        W::End,
    ]);
    Ok(())
}

pub(super) fn exchange<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let bytes = l.classes.load("[B")?;
    register(0, 5, 12, l, c)?;
    let endpoint = connect(class, 5, l, c)?;
    field(class, 0, 0, c);
    c.extend([cast(bytes), W::LocalGet(4)]);
    endpoint.handle(l, c);
    c.extend([
        W::LocalGet(transfer::BUF),
        cast(bytes),
        W::Call(l.import(Import::RmiInvokeTracked)),
        W::LocalSet(ACK_ID),
        W::LocalSet(transfer::BUF),
        W::LocalSet(12),
    ]);
    endpoint.close(l, c)?;
    registry::transport_errors(12, l, c);
    c.extend([
        W::LocalGet(12),
        W::I32Const(7),
        W::I32Eq,
        W::LocalSet(transfer::EXCEPTIONAL),
    ]);
    Ok(())
}

pub(super) fn lookup<R: Read + Seek>(
    class: u32,
    names: u32,
    token: u32,
    interfaces: u32,
    index: u32,
    host: u32,
    client_factory: u32,
    ref2: u32,
    acknowledge: impl Fn(u32, &mut Linker<R>, &mut Vec<W<'static>>) -> Result<()>,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    // A client archive may contain the service contract without the server
    // implementation. Follow classfile edges without linking unrelated types.
    use super::super::jmx::wire::Class::{ConnectionStub, RMIConnector, ServerStub};
    let mut jmx = l.classes.loaded(RMIConnector.name()).is_some();
    let mut children = l.classes.bean_subtypes(|file| {
        // A registry call may be linked before the client's RMIConnector
        // constructor. Look at archive references during the existing scan.
        if !jmx {
            jmx = file.referenced_classes().any(|name| name.starts_with("javax/management/remote/"));
        }
    });
    // A non-null host slot identifies a full stream. Its value is
    // the static stub name or an empty string for a dynamic proxy.
    let mut pending = vec![
        "java/rmi/server/RMIClientSocketFactory".to_string(),
        "java/rmi/server/RMISocketFactory".to_string(),
        "javax/rmi/ssl/SslRMIClientSocketFactory".to_string(),
    ];
    let mut factories = std::collections::BTreeSet::new();
    while let Some(parent) = pending.pop() {
        for name in children.get(&parent).into_iter().flatten() {
            if factories.insert(name.clone()) {
                pending.push(name.clone());
            }
        }
    }
    let mut stubs = children
        .remove("java/rmi/server/RemoteStub")
        .unwrap_or_default();
    if jmx {
        // These two final JDK stubs have no application class file. Only
        // RMIServer is a registry result. newClient returns RMIConnection.
        stubs.push(ServerStub.name().to_owned());
        let connection = l.classes.load(ConnectionStub.name())?;
        l.reflect_allocate(connection)?;
    }
    c.extend([
        W::LocalGet(host),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    if !stubs.is_empty() || !factories.is_empty() {
        let chars = l.classes.load("[C")?;
        let string = l.runtime_string();
        let equals = l.string_equals();
        c.extend([
            W::LocalGet(host),
            cast(chars),
            W::StructNew(string),
            W::LocalSet(host),
            W::Block(BlockType::Empty),
        ]);
        // Only a proxy may omit its stub class. A custom factory
        // requires a separate check even when its stub is present.
        c.extend([
            W::LocalGet(host),
            W::Call(word("", l)),
            W::Call(equals),
            W::BrIf(0),
        ]);
        if !factories.is_empty() {
            l.builtin_instance(builtin(RegistryStub));
            c.extend([
                W::LocalGet(host),
                W::Call(word("sun.rmi.registry.RegistryImpl_Stub", l)),
                W::Call(equals),
                W::BrIf(0),
            ]);
        }
        for name in stubs.iter().filter(|s| s.ends_with("_Stub")) {
            let ty = l.classes.load(name)?;
            if l.classes.access(ty) & (INTERFACE | ABSTRACT) != 0 {
                continue;
            }
            l.reflect_allocate(ty)?;
            c.extend([
                W::LocalGet(host),
                W::Call(word(&name.replace('/', "."), l)),
                W::Call(equals),
                W::BrIf(0),
            ]);
        }
        documents::throw(builtin(UnmarshalException), l, c);
        c.push(W::End);
        let array = l.classes.reference_array().unwrap();
        c.extend([
            W::Block(BlockType::Empty),
            W::LocalGet(names),
            W::RefIsNull,
            W::BrIf(0),
            W::LocalGet(names),
            cast(array),
            W::I32Const(0),
            W::ArrayGet(array),
            W::LocalSet(host),
        ]);
        for name in factories {
            let ty = l.classes.load(&name)?;
            let serial = l.classes.load_builtin(Builtin::Serializable);
            if l.classes.access(ty) & (INTERFACE | ABSTRACT) != 0
                || !l.classes.is_assignable(ty, serial)
            {
                continue;
            }
            l.reflect_allocate(ty)?;
            c.extend([
                W::LocalGet(host),
                W::Call(word(&name.replace('/', "."), l)),
                W::Call(equals),
                W::BrIf(0),
            ]);
        }
        documents::throw(builtin(UnmarshalException), l, c);
        c.push(W::End);
        exceptions::open_catch(c);
        let input = l.builtin_instance(Builtin::ObjectInputStream);
        transfer::open_input_at(class, input, token, interfaces, names, l, c)?;
        c.extend([
            W::LocalGet(names),
            W::Call(virtual_call(
                Builtin::ObjectInputStream,
                "readObject",
                "()Ljava/lang/Object;",
                l,
            )?),
            W::LocalTee(interfaces),
        ]);
        let remote = l.classes.load_builtin(builtin(Remote));
        l.type_test(remote, c);
        let stub = l.classes.load_builtin(builtin(RemoteStub));
        c.extend([
            W::If(BlockType::Empty),
            W::LocalGet(interfaces),
            W::RefTestNonNull(HeapType::Concrete(stub)),
            W::If(BlockType::Result(PAYLOAD)),
        ]);
        field(stub, 0, interfaces, c);
        c.push(W::Else);
        invocation::handler(interfaces, class, l, c)?;
        let handler = l.classes.load_builtin(builtin(Invocation));
        c.extend([
            W::LocalTee(host),
            W::RefTestNonNull(HeapType::Concrete(handler)),
            W::If(BlockType::Result(PAYLOAD)),
        ]);
        field(handler, 0, host, c);
        c.extend([
            W::Else,
            W::RefNull(crate::wasm::bytecode::link::NULL_REF),
            W::End,
            W::End,
            W::LocalSet(host),
        ]);
        register(host, names, index, l, c)?;
        acknowledge(host, l, c)?;
        c.extend([W::LocalGet(interfaces), W::Return, W::End]);
        documents::throw(builtin(UnmarshalException), l, c);
        exceptions::close_catch(c);
        let (error, init) = crate::wasm::bytecode::collections::constructor(
            class,
            builtin(UnmarshalException),
            NESTED,
            l,
        )?;
        c.extend([
            W::LocalTee(interfaces),
            W::RefTestNonNull(HeapType::Concrete(
                l.classes.load_builtin(Builtin::Exception),
            )),
            W::If(BlockType::Empty),
            W::StructNewDefault(error),
            W::LocalTee(names),
            W::Call(word("error unmarshalling return", l)),
            W::LocalGet(interfaces),
            W::Call(init),
            W::LocalGet(names),
            W::Throw(exceptions::TAG),
            W::End,
            W::LocalGet(interfaces),
            W::Throw(exceptions::TAG),
        ]);
    }
    documents::throw(builtin(UnmarshalException), l, c);
    c.push(W::End);
    let mut pending = vec!["java/rmi/Remote".to_owned()];
    let mut candidates = std::collections::BTreeSet::new();
    while let Some(parent) = pending.pop() {
        for name in children.remove(&parent).unwrap_or_default() {
            if l.classes
                .bean_file(&name)
                .is_some_and(|f| f.access & INTERFACE != 0 && f.permitted_subclasses.is_none())
            {
                candidates.insert(name.clone());
                pending.push(name);
            }
        }
    }
    if !candidates.is_empty() {
        let array = l.classes.reference_array().unwrap();
        let types = l.classes.load("[Ljava/lang/Class;")?;
        let reference = l.builtin_instance(builtin(NetworkRef));
        let handler = l.builtin_instance(builtin(Invocation));
        let equals = virtual_call(Builtin::String, "equals", "(Ljava/lang/Object;)Z", l)?;
        let loader = virtual_call(
            Builtin::Class,
            "getClassLoader",
            "()Ljava/lang/ClassLoader;",
            l,
        )?;
        let factory = l.call_with_hint(
            class,
            &MethodRef {
                class: Builtin::Proxy.name().into(),
                name: "newProxyInstance".into(),
                descriptor: "(Ljava/lang/ClassLoader;[Ljava/lang/Class;Ljava/lang/reflect/InvocationHandler;)Ljava/lang/Object;".into(),
            },
            false, None, None, true,
        )?;
        // Keep the order supplied by the proxy descriptor, including when
        // the same signature appears in more than one remote interface.
        // Only singletons are prelinked. Wasmtime's proxy factory handles
        // other lists without enumerating permutations in the client image.
        c.extend([
            W::LocalGet(names),
            cast(array),
            W::ArrayLen,
            l.new_array(types),
            W::LocalSet(interfaces),
            W::I32Const(0),
            W::LocalSet(index),
            W::Loop(BlockType::Empty),
            W::LocalGet(interfaces),
            cast(array),
            W::LocalGet(index),
            W::Block(BlockType::Result(PAYLOAD)),
        ]);
        for name in candidates {
            if !l.register_proxy_interfaces([name.as_str()]) {
                continue;
            }
            let ty = l.classes.load(&name)?;
            c.extend([
                W::LocalGet(names),
                cast(array),
                W::LocalGet(index),
                W::ArrayGet(array),
                W::Call(word(&name.replace('/', "."), l)),
                W::Call(equals),
                W::If(BlockType::Empty),
                W::Call(l.class_mirror(ty).1),
                W::Br(1),
                W::End,
            ]);
        }
        documents::throw(builtin(UnmarshalException), l, c);
        c.extend([
            W::End,
            W::ArraySet(array),
            W::LocalGet(index),
            W::I32Const(1),
            W::I32Add,
            W::LocalTee(index),
            W::LocalGet(names),
            cast(array),
            W::ArrayLen,
            W::I32LtU,
            W::BrIf(0),
            W::End,
            W::LocalGet(interfaces),
            cast(array),
            W::I32Const(0),
            W::ArrayGet(array),
            W::Call(loader),
            W::LocalGet(interfaces),
            W::LocalGet(token),
            W::LocalGet(client_factory),
            W::RefNull(wasm_encoder::RefType::EXTERNREF.heap_type),
            W::LocalGet(ref2),
            W::StructNew(reference),
            W::LocalTee(token),
        ]);
        register(token, host, index, l, c)?;
        // Proxy construction transfers the handler to a runtime image.
        // Its nested RemoteRef has to retain its own dispatch identity too.
        if l.classes.shared_builtin_state() {
            l.enable_runtime_class_definition()?;
            c.extend([
                W::LocalGet(names),
                cast(array),
                W::ArrayLen,
                W::I32Const(1),
                W::I32GtU,
                W::If(BlockType::Empty),
            ]);
            l.publish_shared_object(token, c);
            c.push(W::End);
        }
        c.extend([W::StructNew(handler), W::Call(factory)]);
        acknowledge(token, l, c)?;
        c.push(W::Return);
    } else {
        documents::throw(builtin(UnmarshalException), l, c);
    }
    Ok(())
}
