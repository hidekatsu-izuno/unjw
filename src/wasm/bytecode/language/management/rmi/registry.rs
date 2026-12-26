//! Local and external registries. A lookup handle resolves the port on each
//! operation so it can be obtained before createRegistry and reused after unexport.
use super::*;
use crate::wasm::bytecode::{
    boxing::Primitive,
    collections::{self, Class as Collection},
    instant::static_call,
    link::NULL_REF,
    standard,
};
const MAP: Builtin = Builtin::Collections(Collection::HashMap);
const GET: &str = "(Ljava/lang/Object;)Ljava/lang/Object;";
const PUT: &str = "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;";
const PORT: u32 = 0;
const BINDINGS: u32 = 1;
// The local table key can be disabled independently of the TCP endpoint.
const HOST: u32 = 2;
const TCP_PORT: u32 = 3;
const FACTORY: u32 = 4;
const SOCKET: Builtin = Builtin::Crypto(crate::wasm::bytecode::crypto::Class::Socket);

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Op {
    Create(u32),
    Get(u32, bool),
    Action(bool, Action),
}
#[derive(Clone, Copy, PartialEq)]
pub(in crate::wasm::bytecode) enum Action {
    Bind,
    Rebind,
    Lookup,
    Unbind,
    List,
}

fn global<R: Read + Seek>(l: &mut Linker<R>) -> u32 {
    l.object_constant(MAP, "unjwLocalRmiRegistries").index
}

fn map<R: Read + Seek>(
    class: u32,
    local: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let (ty, init) = collections::constructor(class, MAP, EMPTY, l)?;
    c.extend([W::StructNewDefault(ty), W::LocalTee(local), W::Call(init)]);
    Ok(())
}

fn box_port<R: Read + Seek>(class: u32, l: &mut Linker<R>) -> Result<u32> {
    static_call(
        class,
        Builtin::Wrapper(Primitive::Int),
        "valueOf",
        "(I)Ljava/lang/Integer;",
        l,
    )
}

fn reject<R: Read + Seek>(ex: Builtin, l: &mut Linker<R>, c: &mut Vec<W<'static>>) {
    c.push(W::If(BlockType::Empty));
    documents::throw(ex, l, c);
    c.push(W::End);
}

impl Op {
    pub(super) fn flags(self) -> u16 {
        if matches!(self, Self::Action(false, _)) {
            PUBLIC
        } else {
            PUBLIC | STATIC
        }
    }
    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        l: &mut Linker<R>,
        c: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        let ty = l.builtin_instance(builtin(LocalRegistry));
        match self {
            Self::Create(n) => {
                let slot = global(l);
                let boxed = box_port(class, l)?;
                let put = virtual_call(MAP, "put", PUT, l)?;
                c.extend([W::LocalGet(0), W::I32Const(65535), W::I32GtU]);
                reject(Builtin::IllegalArgumentException, l, c);
                if n == 3 {
                    for i in [1, 2] {
                        c.extend([W::LocalGet(i), W::RefIsNull, W::I32Eqz]);
                        reject(builtin(ExportException), l, c);
                    }
                }
                c.extend([W::GlobalGet(slot), W::RefIsNull, W::If(BlockType::Empty)]);
                map(class, n, l, c)?;
                c.extend([
                    W::LocalGet(n),
                    W::GlobalSet(slot),
                    W::End,
                    W::LocalGet(0),
                    W::Call(l.import(Import::RmiListenWritable)),
                    W::LocalTee(0),
                    W::I32Eqz,
                ]);
                reject(builtin(ExportException), l, c);
                map(class, n, l, c)?;
                c.extend([
                    W::GlobalGet(slot),
                    W::LocalGet(0),
                    W::Call(boxed),
                    W::LocalGet(0),
                    W::LocalGet(n),
                    W::RefNull(NULL_REF),
                    W::LocalGet(0),
                    W::RefNull(NULL_REF),
                    W::StructNew(ty),
                    W::LocalTee(n),
                    W::Call(put),
                    W::Drop,
                    W::LocalGet(n),
                ]);
                Ok(vec![PAYLOAD])
            }
            Self::Get(n, host) => {
                if n > u32::from(host) {
                    let i = u32::from(host);
                    c.extend([
                        W::LocalGet(i),
                        W::I32Const(0),
                        W::I32LeS,
                        W::If(BlockType::Result(I32)),
                        W::I32Const(1099),
                        W::Else,
                        W::LocalGet(i),
                        W::End,
                    ]);
                } else {
                    c.push(W::I32Const(1099));
                }
                c.extend([W::LocalTee(n), W::LocalSet(n + 1)]);
                if host {
                    let equal = virtual_call(
                        Builtin::String,
                        "equalsIgnoreCase",
                        "(Ljava/lang/String;)Z",
                        l,
                    )?;
                    c.extend([
                        W::LocalGet(0),
                        W::RefIsNull,
                        W::I32Eqz,
                        W::If(BlockType::Empty),
                        W::I32Const(0),
                    ]);
                    for name in ["", "localhost", "127.0.0.1", "::1", "[::1]"] {
                        c.extend([
                            W::LocalGet(0),
                            W::Call(word(name, l)),
                            W::Call(equal),
                            W::I32Or,
                        ]);
                    }
                    c.extend([
                        W::I32Eqz,
                        W::If(BlockType::Empty),
                        W::I32Const(-2),
                        W::LocalSet(n),
                        W::End,
                        W::End,
                    ]);
                }
                if n == 3 {
                    c.extend([
                        W::LocalGet(2),
                        W::RefIsNull,
                        W::I32Eqz,
                        W::If(BlockType::Empty),
                        W::I32Const(-2),
                        W::LocalSet(n),
                        W::End,
                    ]);
                }
                c.extend([W::LocalGet(n), W::RefNull(NULL_REF)]);
                if host {
                    c.extend([
                        W::LocalGet(0),
                        W::RefIsNull,
                        W::If(BlockType::Result(PAYLOAD)),
                        W::RefNull(NULL_REF),
                        W::Else,
                    ]);
                    let string = l.runtime_string();
                    let chars = l.classes.load("[C")?;
                    c.extend(standard::text(0, string, chars));
                    c.push(W::End);
                } else {
                    c.push(W::RefNull(NULL_REF));
                }
                c.push(W::LocalGet(n + 1));
                c.push(if n == 3 {
                    W::LocalGet(2)
                } else {
                    W::RefNull(NULL_REF)
                });
                c.push(W::StructNew(ty));
                Ok(vec![I32, I32])
            }
            Self::Action(naming, action) => action.emit(naming, class, ty, l, c),
        }
    }
}

pub(super) struct Endpoint {
    pub(super) host: u32,
    pub(super) tcp_port: u32,
    pub(super) factory: u32,
    pub(super) socket: u32,
}

// JRMP's native I/O cannot run a JSSE key or trust manager callback.
// Finish the handshake in the guest before passing the socket to the host,
// including the connection used to register a distributed GC lease.
pub(super) fn prepare_transport<R: Read + Seek>(
    socket: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    use crate::wasm::bytecode::crypto::Class::{SslSocket, SslSocketImpl};
    let tls = l.classes.load_builtin(Builtin::Crypto(SslSocketImpl));
    let timeout = virtual_call(SOCKET, "getSoTimeout", "()I", l)?;
    let set_timeout = virtual_call(SOCKET, "setSoTimeout", "(I)V", l)?;
    let start = virtual_call(Builtin::Crypto(SslSocket), "startHandshake", EMPTY, l)?;
    // Keep shorter application timeouts. Restore the original value before
    // yielding the connected socket to JRMP.
    const LIMIT_MS: i32 = 10_000;
    c.extend([
        W::LocalGet(socket),
        W::RefTestNonNull(wasm_encoder::HeapType::Concrete(tls)),
        W::If(BlockType::Empty),
        W::Block(BlockType::Empty),
    ]);
    exceptions::open_catch(c);
    c.extend([
        W::LocalGet(socket),
        W::LocalGet(socket),
        W::Call(timeout),
        W::LocalGet(socket),
        W::Call(timeout),
        W::I32Const(1),
        W::I32Sub,
        W::I32Const(LIMIT_MS),
        W::I32GeU,
        W::If(BlockType::Empty),
        W::LocalGet(socket),
        W::I32Const(LIMIT_MS),
        W::Call(set_timeout),
        W::End,
        W::LocalGet(socket),
        W::Call(start),
        W::Call(set_timeout),
        W::Br(2),
    ]);
    exceptions::close_catch(c);
    // Keep the handshake exception on the stack while releasing the socket.
    c.extend([
        W::LocalGet(socket),
        W::Call(virtual_call(SOCKET, "close", EMPTY, l)?),
        W::Throw(exceptions::TAG),
        W::End,
        W::End,
    ]);
    Ok(())
}

impl Endpoint {
    pub(super) fn connect<R: Read + Seek>(
        &self,
        class: u32,
        chars: u32,
        l: &mut Linker<R>,
        c: &mut Vec<W<'static>>,
    ) -> Result<()> {
        let Self {
            host,
            tcp_port,
            factory,
            socket,
        } = *self;
        // The process-wide factory is the fallback for registry handles
        // that have no endpoint-specific client factory.
        let global = l.object_constant(builtin(SocketFactory), "factory").index;
        c.extend([
            W::LocalGet(factory),
            W::RefIsNull,
            W::If(BlockType::Empty),
            W::GlobalGet(global),
            W::LocalSet(factory),
            W::End,
        ]);
        // A factory belongs to the registry handle. Delay connecting until
        // dispatch and keep the resulting socket alive through the host call.
        c.extend([
            W::LocalGet(factory),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::Block(BlockType::Empty),
        ]);
        exceptions::open_catch(c);
        c.extend([
            W::LocalGet(factory),
            W::LocalGet(host),
            W::RefIsNull,
            W::If(BlockType::Result(PAYLOAD)),
            W::Call(word("localhost", l)),
            W::Else,
            W::LocalGet(host),
            cast(chars),
            W::StructNew(l.runtime_string()),
            W::End,
            W::LocalGet(tcp_port),
            W::Call(virtual_call(
                builtin(ClientSockets),
                "createSocket",
                "(Ljava/lang/String;I)Ljava/net/Socket;",
                l,
            )?),
            W::LocalSet(socket),
        ]);
        prepare_transport(socket, l, c)?;
        c.push(W::Br(2));
        exceptions::close_catch(c);
        c.push(W::LocalSet(socket));
        let refused = Builtin::Crypto(crate::wasm::bytecode::crypto::Class::ConnectException);
        for (source, wrapper, message) in [
            (refused, ConnectException, "Connection refused"),
            (
                Builtin::IOException,
                ConnectIOException,
                "Exception creating connection",
            ),
        ] {
            let (error, init) = collections::constructor(class, builtin(wrapper), NESTED, l)?;
            c.extend([
                W::LocalGet(socket),
                W::RefTestNonNull(wasm_encoder::HeapType::Concrete(
                    l.classes.load_builtin(source),
                )),
                W::If(BlockType::Empty),
                W::StructNewDefault(error),
                W::LocalTee(factory),
                W::Call(word(message, l)),
                W::LocalGet(socket),
                W::Call(init),
                W::LocalGet(factory),
                W::Throw(exceptions::TAG),
                W::End,
            ]);
        }
        c.extend([
            W::LocalGet(socket),
            W::Throw(exceptions::TAG),
            W::End,
            W::LocalGet(socket),
            W::RefIsNull,
        ]);
        reject(builtin(ConnectIOException), l, c);
        c.push(W::End);
        Ok(())
    }

    fn emit<R: Read + Seek>(
        &self,
        class: u32,
        chars: u32,
        l: &mut Linker<R>,
        c: &mut Vec<W<'static>>,
    ) -> Result<()> {
        self.connect(class, chars, l, c)?;
        c.extend([
            W::LocalGet(self.host),
            W::RefIsNull,
            W::If(BlockType::Result(PAYLOAD)),
            W::I32Const(0),
            W::ArrayNewDefault(chars),
            W::Else,
            W::LocalGet(self.host),
            W::End,
            cast(chars),
            W::LocalGet(self.tcp_port),
        ]);
        self.handle(l, c);
        Ok(())
    }

    fn acknowledge<R: Read + Seek>(
        &self,
        class: u32,
        uid: u32,
        reference: Option<u32>,
        l: &mut Linker<R>,
        c: &mut Vec<W<'static>>,
    ) -> Result<()> {
        let chars = l.classes.load("[C")?;
        let bytes = l.classes.load("[B")?;
        c.push(W::Block(BlockType::Empty));
        // Keep the registry's pin if the service has no lease handle.
        if let Some(reference) = reference {
            let network = l.classes.load_builtin(builtin(NetworkRef));
            c.extend([
                W::LocalGet(reference),
                W::RefTestNonNull(wasm_encoder::HeapType::Concrete(network)),
                W::I32Eqz,
                W::BrIf(0),
            ]);
            field(network, 2, reference, c);
            c.extend([W::RefIsNull, W::BrIf(0)]);
        }
        exceptions::open_catch(c);
        c.extend([W::RefNull(NULL_REF), W::LocalSet(self.socket)]);
        self.emit(class, chars, l, c)?;
        c.extend([
            W::LocalGet(uid),
            cast(bytes),
            W::Call(l.import(Import::RmiRegistryAck)),
        ]);
        self.close(l, c)?;
        c.push(W::Br(2));
        exceptions::close_catch(c);
        c.extend([
            W::LocalTee(uid),
            W::RefTestNonNull(wasm_encoder::HeapType::Concrete(
                l.classes.load_builtin(Builtin::IOException),
            )),
            W::BrIf(0),
            W::LocalGet(uid),
            W::Throw(exceptions::TAG),
            W::End,
        ]);
        Ok(())
    }

    pub(super) fn handle<R: Read + Seek>(&self, l: &mut Linker<R>, c: &mut Vec<W<'static>>) {
        let socket = self.socket;
        c.extend([
            W::LocalGet(socket),
            W::RefIsNull,
            W::If(BlockType::Result(ValType::EXTERNREF)),
            W::RefNull(wasm_encoder::RefType::EXTERNREF.heap_type),
            W::Else,
        ]);
        field(l.classes.load_builtin(SOCKET), 0, socket, c);
        c.extend([W::RefAsNonNull, W::End]);
    }

    pub(super) fn close<R: Read + Seek>(
        &self,
        l: &mut Linker<R>,
        c: &mut Vec<W<'static>>,
    ) -> Result<()> {
        c.extend([
            W::LocalGet(self.socket),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::LocalGet(self.socket),
            W::Call(virtual_call(SOCKET, "close", EMPTY, l)?),
            W::End,
        ]);
        Ok(())
    }
}

pub(super) fn transport_errors<R: Read + Seek>(
    status: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) {
    for (code, kind) in [
        (1, ConnectException),
        (2, ConnectIOException),
        (3, UnmarshalException),
        (6, MarshalException),
    ] {
        c.extend([W::LocalGet(status), W::I32Const(code), W::I32Eq]);
        reject(builtin(kind), l, c);
    }
}

// RegistryImpl_Stub carries a regular RemoteObject.ref. Reuse the
// registry dispatcher with an external handle for this call.
fn unpack_stub<R: Read + Seek>(
    class: u32,
    ty: u32,
    reference: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let network = l.classes.load_builtin(builtin(NetworkRef));
    let bytes = l.classes.load("[B")?;
    let chars = l.classes.load("[C")?;
    field(class, 0, 0, c);
    c.extend([
        W::LocalTee(reference),
        W::RefTestNonNull(wasm_encoder::HeapType::Concrete(network)),
        W::I32Eqz,
    ]);
    reject(builtin(UnmarshalException), l, c);
    c.extend([W::I32Const(-2), W::RefNull(NULL_REF)]);
    field(network, 0, reference, c);
    c.extend([
        cast(bytes),
        W::I32Const(0),
        W::ArrayNewDefault(chars),
        W::Call(l.import(Import::RmiRefParts)),
    ]);
    field(network, network::FACTORY, reference, c);
    c.extend([W::StructNew(ty), W::LocalSet(0)]);
    Ok(())
}

// A custom factory may contain shared objects. Serialize it with the
// registry stub and name in the same object stream as service stubs.
fn pack_stub<R: Read + Seek>(
    ty: u32,
    value: u32,
    tmp: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let tls = l.classes.load_builtin(network::TLS_FACTORY);
    let bytes = l.classes.load("[B")?;
    let chars = l.classes.load("[C")?;
    c.extend([
        W::Block(BlockType::Empty),
        W::LocalGet(value),
        W::RefTestNonNull(wasm_encoder::HeapType::Concrete(ty)),
        W::I32Eqz,
        W::BrIf(0),
    ]);
    field(ty, FACTORY, value, c);
    c.extend([
        W::LocalTee(tmp),
        W::RefIsNull,
        W::BrIf(0),
        W::LocalGet(tmp),
        W::Call(l.object_class_function()),
        W::Call(l.class_mirror(tls).1),
        W::RefEq,
        W::BrIf(0),
        W::LocalGet(tmp),
    ]);
    let serial = l.classes.load_builtin(Builtin::Serializable);
    l.type_test(serial, c);
    c.push(W::I32Eqz);
    reject(builtin(MarshalException), l, c);
    field(ty, HOST, value, c);
    c.extend([
        W::LocalSet(tmp),
        W::LocalGet(tmp),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        W::Call(word("localhost", l)),
        W::Else,
        W::LocalGet(tmp),
        cast(chars),
        W::StructNew(l.runtime_string()),
        W::End,
        W::LocalSet(tmp),
    ]);
    c.extend(standard::text(tmp, l.runtime_string(), chars));
    field(ty, TCP_PORT, value, c);
    c.extend([
        W::I32Const(22),
        W::ArrayNewDefault(bytes),
        W::Call(l.import(Import::RmiRefToken)),
        W::LocalTee(tmp),
        W::RefIsNull,
    ]);
    reject(builtin(MarshalException), l, c);
    c.push(W::LocalGet(tmp));
    field(ty, FACTORY, value, c);
    c.push(W::RefNull(wasm_encoder::RefType::EXTERNREF.heap_type));
    field(ty, FACTORY, value, c);
    c.extend([
        W::RefIsNull,
        W::I32Eqz,
        W::StructNew(l.builtin_instance(builtin(NetworkRef))),
        W::StructNew(l.builtin_instance(builtin(RegistryStub))),
        W::LocalSet(value),
        W::End,
    ]);
    Ok(())
}

impl Action {
    fn emit<R: Read + Seek>(
        self,
        naming: bool,
        class: u32,
        ty: u32,
        l: &mut Linker<R>,
        c: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        let set = matches!(self, Self::Bind | Self::Rebind);
        let list = self == Self::List;
        let name = u32::from(!naming);
        let count = if list { 1 } else { name + 1 + u32::from(set) };
        let port = count;
        let prefix = count + 1;
        let registry = count + 2;
        let bindings = count + 3;
        let tmp = count + 4;
        let index = count + 5;
        let host = count + 6;
        let tcp_port = count + 7;
        let endpoint = Endpoint {
            host,
            tcp_port,
            factory: count + 8,
            socket: count + 9,
        };
        let uid = count + 10;
        let target_host = count + 11;
        let target_port = count + 12;
        let mut locals = vec![
            I32, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, I32, PAYLOAD, I32, PAYLOAD, PAYLOAD,
        ];
        if self == Self::Lookup {
            locals.extend([PAYLOAD, PAYLOAD, I32]);
        }
        let slot = global(l);
        let get = virtual_call(MAP, "get", GET, l)?;
        let boxed = box_port(class, l)?;
        let string = l.runtime_string();
        if l.classes.builtin(class) == Some(builtin(RegistryStub)) {
            unpack_stub(class, ty, tmp, l, c)?;
        }
        if naming {
            nonnull(0, l, c);
            let chars = l.classes.load("[C")?;
            c.extend(standard::text(0, string, chars));
            c.extend([
                W::Call(l.import(Import::RmiEndpoint)),
                W::LocalSet(name),
                W::LocalSet(prefix),
                W::LocalSet(host),
                W::LocalSet(tcp_port),
                W::LocalTee(port),
                W::I32Const(-1),
                W::I32Eq,
            ]);
            reject(Builtin::MalformedURLException, l, c);
            c.extend([
                W::LocalGet(name),
                W::RefIsNull,
                W::I32Eqz,
                W::If(BlockType::Empty),
                W::LocalGet(name),
                cast(chars),
                W::StructNew(string),
                W::LocalSet(name),
                W::End,
            ]);
            if list {
                c.extend([
                    W::LocalGet(prefix),
                    cast(chars),
                    W::StructNew(string),
                    W::LocalSet(prefix),
                ]);
            }
        } else {
            field(ty, FACTORY, 0, c);
            c.push(W::LocalSet(endpoint.factory));
            field(ty, PORT, 0, c);
            c.push(W::LocalSet(port));
            field(ty, HOST, 0, c);
            c.push(W::LocalSet(host));
            field(ty, TCP_PORT, 0, c);
            c.push(W::LocalSet(tcp_port));
        }
        if naming && self == Self::Lookup {
            c.extend([
                W::LocalGet(name),
                W::RefIsNull,
                W::If(BlockType::Empty),
                W::LocalGet(port),
                W::RefNull(NULL_REF),
                W::LocalGet(host),
                W::LocalGet(tcp_port),
                W::RefNull(NULL_REF),
                W::StructNew(ty),
                W::Return,
                W::End,
            ]);
        }
        if !list {
            nonnull(name, l, c);
        }
        if set {
            nonnull(name + 1, l, c);
        }
        if !naming {
            field(ty, BINDINGS, 0, c);
            c.extend([W::LocalTee(bindings), W::RefIsNull, W::If(BlockType::Empty)]);
        }
        c.extend([
            W::Block(BlockType::Empty),
            W::GlobalGet(slot),
            W::RefIsNull,
            W::BrIf(0),
            W::GlobalGet(slot),
            W::LocalGet(port),
            W::Call(boxed),
            W::Call(get),
            W::LocalTee(registry),
            W::RefIsNull,
            W::BrIf(0),
        ]);
        field(ty, BINDINGS, registry, c);
        c.extend([W::LocalSet(bindings), W::End]);
        if !list {
            let chars = l.classes.load("[C")?;
            c.extend([W::LocalGet(bindings), W::RefIsNull, W::If(BlockType::Empty)]);
            if set {
                // Registry handles have their own wire descriptor. For service
                // proxies, write both arguments together so stream handles
                // include the name preceding the proxy descriptor.
                let value = name + 1;
                pack_stub(ty, value, tmp, l, c)?;
                c.extend([
                    W::LocalGet(value),
                    W::RefTestNonNull(wasm_encoder::HeapType::Concrete(ty)),
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                ]);
                invocation::handler(value, class, l, c)?;
                c.extend([
                    W::RefTestNonNull(wasm_encoder::HeapType::Concrete(
                        l.classes.load_builtin(builtin(Invocation)),
                    )),
                    W::LocalGet(value),
                    W::RefTestNonNull(wasm_encoder::HeapType::Concrete(
                        l.classes.load_builtin(builtin(RemoteStub)),
                    )),
                    W::I32Or,
                    W::I32Eqz,
                ]);
                reject(builtin(MarshalException), l, c);
                transfer::open_output(class, true, registry, tmp, l, c)?;
                let write = virtual_call(
                    Builtin::ObjectOutputStream,
                    "writeObject",
                    "(Ljava/lang/Object;)V",
                    l,
                )?;
                for arg in [name, value] {
                    c.extend([W::LocalGet(registry), W::LocalGet(arg), W::Call(write)]);
                }
                transfer::finish_output(registry, tmp, l, c)?;
                endpoint.emit(class, chars, l, c)?;
                c.extend([
                    W::I32Const(if self == Self::Bind { 0 } else { 3 }),
                    W::LocalGet(tmp),
                    cast(l.classes.load("[B")?),
                    W::Call(l.import(Import::RmiRegistryBind)),
                    W::LocalSet(port),
                    W::Else,
                ]);
                field(ty, BINDINGS, value, c);
                c.extend([W::RefIsNull, W::I32Eqz]);
                reject(builtin(MarshalException), l, c);
                let tls = l.classes.load_builtin(network::TLS_FACTORY);
                // A subclass can carry additional state or change how sockets
                // are opened. Only encode the exact JDK TLS factory here.
                field(ty, FACTORY, value, c);
                c.extend([
                    W::LocalTee(tmp),
                    W::RefIsNull,
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                    W::LocalGet(tmp),
                    W::Call(l.object_class_function()),
                    W::Call(l.class_mirror(tls).1),
                    W::RefEq,
                    W::I32Eqz,
                ]);
                reject(builtin(MarshalException), l, c);
                c.extend([
                    W::I32Const(crate::wasm::archive_runtime::rmi::TLS_TARGET),
                    W::LocalSet(index),
                    W::End,
                ]);
            }
            endpoint.emit(class, chars, l, c)?;
            if self == Self::Lookup {
                c.extend(standard::text(name, string, chars));
                let strings = l.classes.load("[Ljava/lang/String;")?;
                let bytes = l.classes.load("[B")?;
                c.extend([
                    W::I32Const(0),
                    W::ArrayNewDefault(strings),
                    W::StructNewDefault(string),
                    W::I32Const(14),
                    W::ArrayNewDefault(bytes),
                    W::LocalTee(uid),
                    cast(bytes),
                    W::Call(l.import(Import::RmiLookup)),
                    W::LocalSet(index),
                    W::LocalSet(tmp),
                    W::LocalSet(prefix),
                    W::LocalSet(target_port),
                    W::LocalSet(target_host),
                    W::LocalSet(port),
                ]);
            } else {
                c.push(W::I32Const(match self {
                    Self::Bind => 0,
                    Self::Lookup => 2,
                    Self::Rebind => 3,
                    Self::Unbind => 4,
                    Self::List => unreachable!(),
                }));
                if set {
                    c.extend([W::LocalGet(index), W::I32Or]);
                }
                c.extend(standard::text(name, string, chars));
                if set {
                    let value = name + 1;
                    field(ty, HOST, value, c);
                    c.push(W::RefCastNullable(wasm_encoder::HeapType::Concrete(chars)));
                    field(ty, TCP_PORT, value, c);
                } else {
                    c.extend([
                        W::RefNull(wasm_encoder::HeapType::Concrete(chars)),
                        W::I32Const(0),
                    ]);
                }
                c.extend([
                    W::Call(l.import(Import::RmiRegistryCall)),
                    W::LocalSet(tcp_port),
                    W::LocalSet(host),
                    W::LocalSet(port),
                ]);
            }
            if set {
                c.push(W::End);
            }
            endpoint.close(l, c)?;
            transport_errors(port, l, c);
            for (status, kind) in [(4, NotBoundException), (5, AlreadyBoundException)] {
                c.extend([
                    W::LocalGet(port),
                    W::I32Const(status),
                    W::I32Eq,
                    W::If(BlockType::Empty),
                ]);
                exceptions::throw_new_with_message(
                    l.exception(builtin(kind)),
                    W::LocalGet(name),
                    c,
                );
                c.push(W::End);
            }
            if self == Self::Lookup {
                // The service endpoint has its own factory, independent of
                // the socket used to contact the registry.
                c.extend([
                    W::LocalGet(index),
                    W::I32Eqz,
                    W::I32Eqz,
                    W::LocalSet(port),
                    W::LocalGet(index),
                    W::I32Const(crate::wasm::archive_runtime::rmi::LOOKUP_TLS),
                    W::I32Eq,
                    W::If(BlockType::Empty),
                    W::StructNewDefault(l.builtin_instance(network::TLS_FACTORY)),
                    W::LocalSet(bindings),
                    W::End,
                    W::LocalGet(tmp),
                    W::RefIsNull,
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                ]);
                network::lookup(
                    class,
                    prefix,
                    tmp,
                    registry,
                    index,
                    target_host,
                    bindings,
                    port,
                    |reference, l, c| endpoint.acknowledge(class, uid, Some(reference), l, c),
                    l,
                    c,
                )?;
                c.push(W::End);
                endpoint.acknowledge(class, uid, None, l, c)?;
                // A deserialized remote reference never aliases a local
                // registry, even if its endpoint uses the same port.
                c.extend([
                    W::I32Const(-2),
                    W::RefNull(NULL_REF),
                    W::LocalGet(target_host),
                    W::LocalGet(target_port),
                    W::LocalGet(bindings),
                    W::StructNew(ty),
                ]);
            }
            c.extend([W::Return, W::End]);
        }
        if set {
            unicast::substitute(name + 1, tmp, W::LocalSet(name + 1), l, c)?;
        }
        if !naming {
            c.push(W::End);
        }
        // All mutations are local to the guest. No network shadow copy.
        if matches!(self, Self::Bind | Self::Unbind) {
            c.extend([
                W::LocalGet(bindings),
                W::LocalGet(name),
                W::Call(virtual_call(
                    MAP,
                    "containsKey",
                    "(Ljava/lang/Object;)Z",
                    l,
                )?),
            ]);
            if self == Self::Unbind {
                c.push(W::I32Eqz);
            }
            c.push(W::If(BlockType::Empty));
            exceptions::throw_new_with_message(
                l.exception(builtin(if set {
                    AlreadyBoundException
                } else {
                    NotBoundException
                })),
                W::LocalGet(name),
                c,
            );
            c.extend([W::End]);
        }
        if !list {
            c.push(W::LocalGet(bindings));
        }
        match self {
            Self::List => {
                let strings = l.classes.load("[Ljava/lang/String;")?;
                let set = Builtin::Collections(Collection::Set);
                let chars = l.classes.load("[C")?;
                c.extend([
                    W::LocalGet(bindings),
                    W::RefIsNull,
                    W::If(BlockType::Result(PAYLOAD)),
                ]);
                endpoint.emit(class, chars, l, c)?;
                c.extend([
                    W::I32Const(0),
                    W::ArrayNewDefault(strings),
                    W::StructNewDefault(string),
                    W::Call(l.import(Import::RmiRegistryList)),
                    W::LocalSet(tmp),
                    W::LocalSet(port),
                ]);
                endpoint.close(l, c)?;
                transport_errors(port, l, c);
                c.extend([
                    W::LocalGet(tmp),
                    W::Else,
                    W::LocalGet(bindings),
                    W::Call(virtual_call(MAP, "keySet", "()Ljava/util/Set;", l)?),
                    W::I32Const(0),
                    W::ArrayNewDefault(strings),
                    W::Call(virtual_call(
                        set,
                        "toArray",
                        "([Ljava/lang/Object;)[Ljava/lang/Object;",
                        l,
                    )?),
                    W::End,
                ]);
                if naming {
                    c.extend([
                        W::LocalSet(tmp),
                        W::Block(BlockType::Empty),
                        W::Loop(BlockType::Empty),
                        W::LocalGet(index),
                        W::LocalGet(tmp),
                        cast(strings),
                        W::ArrayLen,
                        W::I32GeU,
                        W::BrIf(1),
                        W::LocalGet(tmp),
                        cast(strings),
                        W::LocalGet(index),
                        W::LocalGet(prefix),
                        W::LocalGet(tmp),
                        cast(strings),
                        W::LocalGet(index),
                        W::ArrayGet(strings),
                        W::Call(l.concatenate_strings(2)),
                        W::ArraySet(strings),
                        W::LocalGet(index),
                        W::I32Const(1),
                        W::I32Add,
                        W::LocalSet(index),
                        W::Br(0),
                        W::End,
                        W::End,
                        W::LocalGet(tmp),
                    ]);
                }
            }
            Self::Bind | Self::Rebind => {
                c.extend([
                    W::LocalGet(name),
                    W::LocalGet(name + 1),
                    W::Call(virtual_call(MAP, "put", PUT, l)?),
                    W::Drop,
                ]);
            }
            Self::Unbind => {
                c.extend([
                    W::LocalGet(name),
                    W::Call(virtual_call(MAP, "remove", GET, l)?),
                    W::Drop,
                ]);
            }
            Self::Lookup => {
                c.extend([
                    W::LocalGet(name),
                    W::Call(get),
                    W::LocalTee(tmp),
                    W::RefIsNull,
                    W::If(BlockType::Empty),
                ]);
                exceptions::throw_new_with_message(
                    l.exception(builtin(NotBoundException)),
                    W::LocalGet(name),
                    c,
                );
                // A non-null registry local distinguishes stub dispatch
                // from calls made directly on the registry implementation.
                c.extend([
                    W::End,
                    W::LocalGet(registry),
                    W::RefIsNull,
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                ]);
                unicast::substitute(tmp, registry, W::LocalSet(tmp), l, c)?;
                c.extend([W::End, W::LocalGet(tmp)]);
            }
        }
        Ok(locals)
    }
}

pub(super) fn unexport_registry<R: Read + Seek>(
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    exported(l, c, true)
}
pub(super) fn return_stub<R: Read + Seek>(
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    exported(l, c, false)
}
fn exported<R: Read + Seek>(
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
    remove: bool,
) -> Result<()> {
    let ty = l.classes.load_builtin(builtin(LocalRegistry));
    let slot = global(l);
    let boxed = box_port(ty, l)?;
    let get = virtual_call(MAP, "get", GET, l)?;

    c.extend([
        W::LocalGet(0),
        W::RefTestNonNull(wasm_encoder::HeapType::Concrete(ty)),
        W::If(BlockType::Empty),
        W::GlobalGet(slot),
        W::RefIsNull,
    ]);
    reject(builtin(NoSuchObjectException), l, c);
    c.push(W::GlobalGet(slot));
    field(ty, PORT, 0, c);
    c.extend([
        W::Call(boxed),
        W::Call(get),
        W::LocalGet(0),
        W::RefEq,
        W::I32Eqz,
    ]);
    reject(builtin(NoSuchObjectException), l, c);
    if remove {
        field(ty, PORT, 0, c);
        c.push(W::Call(l.import(Import::RmiStop)));
        c.push(W::GlobalGet(slot));
        field(ty, PORT, 0, c);
        c.extend([
            W::Call(boxed),
            W::Call(virtual_call(MAP, "remove", GET, l)?),
            W::Drop,
            W::I32Const(1),
        ]);
    } else {
        field(ty, PORT, 0, c);
        c.extend([W::RefNull(NULL_REF), W::RefNull(NULL_REF)]);
        field(ty, PORT, 0, c);
        c.extend([
            W::RefNull(NULL_REF),
            W::StructNew(l.builtin_instance(builtin(LocalRegistry))),
        ]);
    }
    c.extend([W::Return, W::End]);
    Ok(())
}
