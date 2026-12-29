use std::io::{Read, Seek};

mod connection;
mod content;
mod factory;
mod handler;
pub(super) use handler::FIELD as HANDLER;
mod jar;
pub(in crate::wasm::bytecode) use jar::close_jar_stream;
mod ordinary;
mod parts;
mod retry;
pub(in crate::wasm::bytecode) use connection::FIELDS as URL_CONNECTION_FIELDS;
pub(in crate::wasm::bytecode) use connection::HTTP_FIELDS as HTTP_URL_CONNECTION_FIELDS;
pub(in crate::wasm::bytecode) use connection::STATE as HTTP_URL_STATE;
pub(in crate::wasm::bytecode) use connection::connection_field;
pub(in crate::wasm::bytecode) use retry::FIELDS as HTTP_RETRY_FIELDS;

use anyhow::Result;
use wasm_encoder::{BlockType, HeapType, Instruction as W, ValType};

use crate::{
    java::classfile::MethodRef,
    wasm::archive_runtime::{Import, url as abi, web},
};

use super::super::{
    Body, Signature, Value, concat,
    documents::{field, virtual_call},
    exceptions::{self, Builtin, PAYLOAD, TAG},
    link::{Linker, NULL_REF},
};
use super::{ENTRY_JRT, Table, web_stream, web_text};

impl Table {
    pub fn url_by_address<R: Read + Seek>(
        self,
        linker: &mut Linker<R>,
    ) -> Result<(Signature, Body)> {
        const ADDRESS: u32 = 0;
        const LOW: u32 = 1;
        const HIGH: u32 = 2;
        const MID: u32 = 3;
        const SLOT: u32 = 4;
        const ENTRY: u32 = 5;
        const ORDER: u32 = 6;

        let mut code = Vec::new();
        self.entries.init(self.ints, &mut code);
        code.extend([
            W::I32Const(self.url_count),
            W::LocalSet(HIGH),
            W::Block(BlockType::Empty),
            W::Loop(BlockType::Empty),
            W::LocalGet(LOW),
            W::LocalGet(HIGH),
            W::I32GeU,
            W::BrIf(1),
            W::LocalGet(LOW),
            W::LocalGet(HIGH),
            W::I32Add,
            W::I32Const(1),
            W::I32ShrU,
            W::LocalTee(MID),
            W::I32Const(self.url_index),
            W::I32Add,
            W::LocalSet(SLOT),
        ]);
        self.int(self.entries, SLOT, 0, &mut code);
        code.extend([W::LocalSet(ENTRY), W::LocalGet(ADDRESS)]);
        self.url_address(ENTRY, true, &mut code);
        let compare = virtual_call(
            Builtin::String,
            "compareTo",
            "(Ljava/lang/String;)I",
            linker,
        )?;
        code.extend([
            W::Call(compare),
            W::LocalTee(ORDER),
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::LocalGet(ENTRY),
        ]);
        indexed_url(linker, &mut code);
        code.extend([
            W::Return,
            W::End,
            W::LocalGet(ORDER),
            W::I32Const(0),
            W::I32LtS,
            W::If(BlockType::Empty),
            W::LocalGet(MID),
            W::LocalSet(HIGH),
            W::Else,
            W::LocalGet(MID),
            W::I32Const(1),
            W::I32Add,
            W::LocalSet(LOW),
            W::End,
            W::Br(0),
            W::End,
            W::End,
            W::RefNull(NULL_REF),
            W::End,
        ]);
        Ok((
            Signature {
                params: vec![Value::Ref(self.string)],
                result: Some(Value::Ref(linker.classes.load_builtin(Builtin::Url))),
            },
            Body::new([ValType::I32; 6], code),
        ))
    }
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum UrlMethod {
    Constructor,
    FromUri,
    ContextConstructor(bool),
    Handler(handler::Method),
    ComponentConstructor { port: bool, handler: bool },
    SetHandlerFactory,
    Connection(connection::Method),
    JarConnection(jar::Method),
    Retry(retry::Method),
    OpenStream,
    OpenConnection,
    OpenProxy,
    Connect,
    GetUrl,
    Content(bool),
    ContentType,
    ContentLength(bool),
    FullAddress,
    EntryPath,
    FilePath,
    ToUri,
    Protocol,
    Host,
    AbsentString(i32),
    Port,
    DefaultPort,
    Equals,
    SameFile,
    HashCode,
}

impl UrlMethod {
    const OPERATIONS: &[(&str, &str, Self)] = &[
        ("getContent", content::ANY, Self::Content(false)),
        ("getContent", content::TYPED, Self::Content(true)),
        ("<init>", "(Ljava/lang/String;)V", Self::Constructor),
        (
            "of",
            "(Ljava/net/URI;Ljava/net/URLStreamHandler;)Ljava/net/URL;",
            Self::FromUri,
        ),
        (
            "<init>",
            "(Ljava/net/URL;Ljava/lang/String;)V",
            Self::ContextConstructor(false),
        ),
        (
            "<init>",
            "(Ljava/net/URL;Ljava/lang/String;Ljava/net/URLStreamHandler;)V",
            Self::ContextConstructor(true),
        ),
        (
            "<init>",
            "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V",
            Self::ComponentConstructor {
                port: false,
                handler: false,
            },
        ),
        (
            "<init>",
            "(Ljava/lang/String;Ljava/lang/String;ILjava/lang/String;)V",
            Self::ComponentConstructor {
                port: true,
                handler: false,
            },
        ),
        (
            "<init>",
            "(Ljava/lang/String;Ljava/lang/String;ILjava/lang/String;Ljava/net/URLStreamHandler;)V",
            Self::ComponentConstructor {
                port: true,
                handler: true,
            },
        ),
        (
            "setURLStreamHandlerFactory",
            "(Ljava/net/URLStreamHandlerFactory;)V",
            Self::SetHandlerFactory,
        ),
        ("openStream", "()Ljava/io/InputStream;", Self::OpenStream),
        (
            "openConnection",
            "(Ljava/net/Proxy;)Ljava/net/URLConnection;",
            Self::OpenProxy,
        ),
        (
            "openConnection",
            "()Ljava/net/URLConnection;",
            Self::OpenConnection,
        ),
        ("toExternalForm", "()Ljava/lang/String;", Self::FullAddress),
        ("toString", "()Ljava/lang/String;", Self::FullAddress),
        ("getFile", "()Ljava/lang/String;", Self::FilePath),
        ("getPath", "()Ljava/lang/String;", Self::EntryPath),
        ("toURI", "()Ljava/net/URI;", Self::ToUri),
        ("getProtocol", "()Ljava/lang/String;", Self::Protocol),
        ("getHost", "()Ljava/lang/String;", Self::Host),
        (
            "getAuthority",
            "()Ljava/lang/String;",
            Self::AbsentString(abi::AUTHORITY),
        ),
        (
            "getQuery",
            "()Ljava/lang/String;",
            Self::AbsentString(abi::QUERY),
        ),
        (
            "getRef",
            "()Ljava/lang/String;",
            Self::AbsentString(abi::REF),
        ),
        (
            "getUserInfo",
            "()Ljava/lang/String;",
            Self::AbsentString(abi::USER_INFO),
        ),
        ("getPort", "()I", Self::Port),
        ("getDefaultPort", "()I", Self::DefaultPort),
        ("sameFile", "(Ljava/net/URL;)Z", Self::SameFile),
        ("equals", "(Ljava/lang/Object;)Z", Self::Equals),
        ("hashCode", "()I", Self::HashCode),
    ];

    const CONNECTION: &[(&str, &str, Self)] = &[
        ("getContent", content::ANY, Self::Content(false)),
        ("getContent", content::TYPED, Self::Content(true)),
        ("connect", "()V", Self::Connect),
        ("getURL", "()Ljava/net/URL;", Self::GetUrl),
        (
            "getInputStream",
            "()Ljava/io/InputStream;",
            Self::OpenStream,
        ),
        ("getContentType", "()Ljava/lang/String;", Self::ContentType),
        ("getContentLength", "()I", Self::ContentLength(false)),
        ("getContentLengthLong", "()J", Self::ContentLength(true)),
    ];

    pub fn signatures() -> impl Iterator<Item = (&'static str, &'static str)> {
        Self::OPERATIONS
            .iter()
            .map(|&(name, descriptor, _)| (name, descriptor))
    }

    pub fn find(name: &str, descriptor: &str) -> Option<Self> {
        Self::OPERATIONS
            .iter()
            .find(|&&(method, signature, _)| (method, signature) == (name, descriptor))
            .map(|&(_, _, operation)| operation)
    }

    pub fn handler_signatures() -> impl Iterator<Item = (&'static str, &'static str)> {
        handler::Method::operation_signatures(Builtin::UrlStreamHandler)
    }

    pub fn handler_find(name: &str, descriptor: &str) -> Option<Self> {
        handler::Method::operation(Builtin::UrlStreamHandler, name, descriptor).map(Self::Handler)
    }

    pub fn factory_signatures() -> [(&'static str, &'static str); 1] {
        [("createURLStreamHandler", factory::CREATE)]
    }

    pub fn native_constructor<R: Read + Seek>(linker: &mut Linker<R>) -> Result<(Signature, Body)> {
        let url = linker.classes.load_builtin(Builtin::Url);
        let signature = Signature {
            params: vec![Value::Ref(url), Value::Ref(linker.runtime_string())],
            result: None,
        };
        Ok((signature, ordinary::construct(url, linker, Vec::new())?))
    }

    pub fn factory_lookup<R: Read + Seek>(linker: &mut Linker<R>) -> Result<(Signature, Body)> {
        factory::lookup(linker)
    }

    pub fn connection(owner: Builtin, name: &str, descriptor: &str) -> Option<Self> {
        // Application subclasses inherit the header-based accessors. The archive
        // implementation below obtains metadata directly from the resource table.
        if owner == Builtin::UrlConnection {
            match (name, descriptor) {
                ("getContentType", "()Ljava/lang/String;") => {
                    return Some(Self::Connection(connection::Method::ContentHeader(
                        "content-type",
                    )));
                }
                ("getContentLength", "()I") => {
                    return Some(Self::Connection(connection::Method::LengthHeader(false)));
                }
                ("getContentLengthLong", "()J") => {
                    return Some(Self::Connection(connection::Method::LengthHeader(true)));
                }
                _ => {}
            }
        }
        if owner == Builtin::HttpRetryException {
            return retry::Method::find(name, descriptor).map(Self::Retry);
        }
        if let Some(method) = connection::Method::find(owner, name, descriptor) {
            return Some(Self::Connection(method));
        }
        if let Some(method) = jar::Method::find(owner, name, descriptor) {
            return Some(Self::JarConnection(method));
        }
        let methods = if matches!(
            owner,
            Builtin::UrlConnection | Builtin::ArchiveUrlConnection
        ) {
            Self::CONNECTION
        } else {
            &[]
        };
        methods
            .iter()
            .find(|&&(method, signature, _)| (method, signature) == (name, descriptor))
            .map(|&(_, _, operation)| operation)
    }

    pub fn connection_signatures(
        owner: Builtin,
    ) -> impl Iterator<Item = (&'static str, &'static str)> {
        let methods = if matches!(
            owner,
            Builtin::UrlConnection | Builtin::ArchiveUrlConnection
        ) {
            Self::CONNECTION
        } else {
            &[]
        };
        methods
            .iter()
            .map(|&(name, descriptor, _)| (name, descriptor))
            .chain(connection::Method::signatures(owner))
            .chain(jar::Method::signatures(owner))
            .chain(
                (owner == Builtin::HttpRetryException)
                    .then(retry::Method::signatures)
                    .into_iter()
                    .flatten(),
            )
    }

    pub fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        if matches!(self, Self::FromUri) {
            return handler::from_uri(class, linker, code);
        }
        if matches!(self, Self::Constructor) {
            let context = linker
                .construct(
                    class,
                    &MethodRef {
                        class: Builtin::Url.name().into(),
                        name: "<init>".into(),
                        descriptor: "(Ljava/net/URL;Ljava/lang/String;)V".into(),
                    },
                    class,
                    class,
                )?
                .expect("context URL constructor");
            if !factory::discovery(linker) {
                code.extend([
                    W::GlobalGet(factory::installed(linker)),
                    W::RefIsNull,
                    W::If(BlockType::Empty),
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::Call(linker.native_url_constructor()),
                    W::Return,
                    W::End,
                ]);
            }
            code.extend([
                W::LocalGet(0),
                W::RefNull(NULL_REF),
                W::LocalGet(1),
                W::Call(context),
                W::End,
            ]);
            return Ok(Body::new([], code));
        }
        if matches!(self, Self::SetHandlerFactory) {
            return factory::set(class, linker, code);
        }
        if let Self::ContextConstructor(explicit) = self {
            return handler::construct(class, explicit, linker, code);
        }
        if let Self::OpenProxy = self {
            return connection::open_proxy(class, linker, code);
        }
        if let Self::Handler(method) = self {
            return method.emit(class, linker, code);
        }
        if let Self::ComponentConstructor { port, handler } = self {
            return parts::construct(class, port, handler, linker, code);
        }
        if let Self::Connection(method) = self {
            return method.emit(class, linker, code);
        }
        if let Self::JarConnection(method) = self {
            return method.emit(class, linker, code);
        }
        if let Self::Retry(method) = self {
            return method.emit(class, linker, code);
        }
        if let Self::Content(typed) = self {
            return content::emit(class, typed, linker, code);
        }
        let connection = linker.classes.builtin(class) != Some(Builtin::Url);
        let url = linker.classes.load_builtin(Builtin::Url);
        let cast = W::RefCastNonNull(HeapType::Concrete(url));
        let entry = W::StructGet {
            struct_type_index: url,
            field_index: 0,
        };
        let cached_hash = !connection && handler::dispatch(self, url, linker, &mut code)?;
        if !connection {
            parts::read(self, url, linker, &mut code)?;
        }
        let ordinary = !connection && ordinary::branch(self, url, linker, &mut code)?;
        if !connection {
            if matches!(self, Self::OpenStream) {
                // A URL published by URLClassLoader uses the cached JarFile, while
                // unmarked indexed URLs keep the lightweight archive stream.
                field(url, 1, 0, &mut code);
                code.push(W::RefIsNull);
                field(url, 2, 0, &mut code);
                code.extend([
                    W::RefIsNull,
                    W::I32Eqz,
                    W::I32And,
                    W::If(BlockType::Empty),
                    W::LocalGet(0),
                    W::Call(virtual_call(
                        Builtin::Url,
                        "openConnection",
                        "()Ljava/net/URLConnection;",
                        linker,
                    )?),
                    W::Call(virtual_call(
                        Builtin::JarUrlConnection,
                        "getInputStream",
                        "()Ljava/io/InputStream;",
                        linker,
                    )?),
                    W::Return,
                    W::End,
                ]);
            }
            match self {
                Self::FullAddress | Self::EntryPath | Self::FilePath | Self::Protocol => {
                    let slot = match self {
                        Self::FullAddress => 1,
                        Self::Protocol => 2,
                        _ => 3,
                    };
                    field(url, slot, 0, &mut code);
                    code.extend([W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty)]);
                    field(url, slot, 0, &mut code);
                    code.extend([W::Return, W::End]);
                }
                Self::OpenStream | Self::OpenConnection => {
                    field(url, 1, 0, &mut code);
                    code.extend([W::RefIsNull, W::I32Eqz]);
                    if linker.classes.separate_application_loader() {
                        field(url, 0, 0, &mut code);
                        code.extend([W::I32Const(0), W::I32LtS, W::I32And]);
                    }
                    if matches!(self, Self::OpenConnection) {
                        field(url, 0, 0, &mut code);
                        code.extend([W::I32Const(parts::ENTRY), W::I32GtS, W::I32And]);
                    }
                    code.push(W::If(BlockType::Empty));
                    let detail = concat::word("Code source URL has no stream handler", linker);
                    code.extend(exceptions::new_throwable(
                        linker.exception(Builtin::IOException),
                        W::RefNull(NULL_REF),
                        W::Call(detail),
                        true,
                    ));
                    code.extend([W::Throw(TAG), W::End]);
                }
                _ => {}
            }
        }
        let mut locals = if cached_hash {
            vec![ValType::I32]
        } else {
            Vec::new()
        };
        match self {
            Self::Constructor
            | Self::FromUri
            | Self::Content(_)
            | Self::ContextConstructor(_)
            | Self::OpenProxy
            | Self::Handler(_)
            | Self::ComponentConstructor { .. }
            | Self::SetHandlerFactory
            | Self::Connection(_)
            | Self::JarConnection(_)
            | Self::Retry(_) => {
                unreachable!()
            }
            Self::OpenStream
            | Self::FullAddress
            | Self::EntryPath
            | Self::FilePath
            | Self::ContentLength(_)
            | Self::ContentType => {
                code.push(W::LocalGet(0));
                if connection {
                    code.extend(connection_url(class));
                }
                code.extend([cast, entry, W::LocalSet(1)]);
                locals.push(ValType::I32);
                let table = linker.resource_table()?;
                if linker.web_payload.is_some() {
                    code.extend([
                        W::LocalGet(1),
                        W::I32Const(0),
                        W::I32LtS,
                        W::If(BlockType::Empty),
                    ]);
                    match self {
                        Self::OpenStream => web_stream(1, 2, 3, true, linker, &mut code),
                        Self::ContentType => {
                            web_text(W::LocalGet(1), web::MIME_TYPE, None, 2, linker, &mut code)?
                        }
                        Self::ContentLength(wide) => {
                            code.extend([
                                W::LocalGet(1),
                                W::Call(linker.import(Import::ServletResourceRange)),
                                W::LocalSet(2),
                                W::I32Const(0),
                                W::I32LtS,
                                W::If(BlockType::Result(ValType::I32)),
                                W::I32Const(-1),
                                W::Else,
                                W::LocalGet(2),
                                W::End,
                            ]);
                            if wide {
                                code.push(W::I64ExtendI32S);
                            }
                        }
                        _ => web_text(
                            W::LocalGet(1),
                            if matches!(self, Self::FullAddress) {
                                web::ADDRESS
                            } else {
                                web::ENTRY_PATH
                            },
                            None,
                            2,
                            linker,
                            &mut code,
                        )?,
                    }
                    code.extend([W::Return, W::End]);
                }
                match self {
                    Self::OpenStream => {
                        locals.extend([ValType::I32; 2]);
                        table.open_stream(1, 2, true, &mut code);
                    }
                    Self::ContentLength(wide) => {
                        locals.push(ValType::I32);
                        table.entries.init(table.ints, &mut code);
                        table.int(table.entries, 1, 1, &mut code);
                        if wide {
                            code.push(W::I64ExtendI32S);
                        }
                    }
                    Self::ContentType => {
                        locals.push(PAYLOAD);
                        code.push(W::RefNull(NULL_REF));
                    }
                    _ => {
                        locals.push(PAYLOAD);
                        table.url_address(1, matches!(self, Self::FullAddress), &mut code);
                    }
                }
            }
            Self::ToUri => {
                let uri = Builtin::Http(super::super::http::Class::Uri);
                let target = linker.builtin_instance(uri);
                let constructor = linker
                    .construct(
                        class,
                        &MethodRef {
                            class: uri.name().into(),
                            name: "<init>".into(),
                            descriptor: "(Ljava/lang/String;)V".into(),
                        },
                        target,
                        target,
                    )?
                    .expect("URI constructor");
                let external = virtual_call(
                    Builtin::Url,
                    "toExternalForm",
                    "()Ljava/lang/String;",
                    linker,
                )?;
                code.extend([
                    W::StructNewDefault(target),
                    W::LocalTee(1),
                    W::LocalGet(0),
                    W::Call(external),
                    W::Call(constructor),
                    W::LocalGet(1),
                    W::RefCastNonNull(HeapType::Concrete(target)),
                    W::LocalGet(0),
                    W::StructSet {
                        struct_type_index: target,
                        field_index: 1,
                    },
                    W::LocalGet(1),
                ]);
                locals.push(PAYLOAD);
            }
            Self::OpenConnection => {
                connection::open(url, linker, &mut code)?;
                locals.extend([PAYLOAD, ValType::I32]);
            }
            Self::Connect => {}
            Self::GetUrl => {
                code.push(W::LocalGet(0));
                code.extend(connection_url(class));
            }
            Self::Protocol => {
                let table = linker.resource_table()?;
                locals.push(ValType::I32);
                field(url, 0, 0, &mut code);
                code.extend([
                    W::LocalTee(1),
                    W::I32Const(0),
                    W::I32GeS,
                    W::If(BlockType::Empty),
                ]);
                table.entries.init(table.ints, &mut code);
                table.int(table.entries, 1, ENTRY_JRT, &mut code);
                code.extend([
                    W::If(BlockType::Empty),
                    W::Call(concat::word("jrt", linker)),
                    W::Return,
                    W::End,
                    W::End,
                    W::Call(concat::word("jar", linker)),
                ]);
            }
            Self::Host | Self::Port => {
                http_default_port(url, linker, &mut code)?;
                let to_uri = virtual_call(Builtin::Url, "toURI", "()Ljava/net/URI;", linker)?;
                let (name, descriptor, fallback) = if matches!(self, Self::Host) {
                    (
                        "getHost",
                        "()Ljava/lang/String;",
                        W::Call(linker.string_literal(&[]).1),
                    )
                } else {
                    ("getPort", "()I", W::I32Const(-1))
                };
                let uri = Builtin::Http(super::super::http::Class::Uri);
                let component = virtual_call(uri, name, descriptor, linker)?;
                code.extend([
                    W::I32Const(0),
                    W::I32GtS,
                    W::If(BlockType::Empty),
                    W::LocalGet(0),
                    W::Call(to_uri),
                    W::Call(component),
                    W::Return,
                    W::End,
                    fallback,
                ]);
            }
            Self::AbsentString(abi::REF) if linker.classes.target_release() >= 9 => {
                // Embedded archive URLs store their address and path directly.
                // Ordinary and custom-handler URLs have already returned above.
                field(url, 1, 0, &mut code);
                code.extend([W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty)]);
                field(url, 1, 0, &mut code);
                code.extend([
                    W::Call(concat::word("#runtime", linker)),
                    W::Call(virtual_call(
                        Builtin::String,
                        "endsWith",
                        "(Ljava/lang/String;)Z",
                        linker,
                    )?),
                    W::If(BlockType::Empty),
                    W::Call(concat::word("runtime", linker)),
                    W::Return,
                    W::End,
                    W::End,
                    W::RefNull(NULL_REF),
                ]);
            }
            Self::AbsentString(_) => code.push(W::RefNull(NULL_REF)),
            Self::DefaultPort => http_default_port(url, linker, &mut code)?,
            Self::HashCode => {
                if linker.classes.separate_application_loader() {
                    // Boot's nested handler uses the URLStreamHandler hash
                    // with an empty host and no default port.
                    let scratch = 1 + locals.len() as u32;
                    locals.push(PAYLOAD);
                    ordinary::protocol(url, "nested", linker, &mut code)?;
                    code.push(W::If(BlockType::Empty));
                    handler::hash_components(0, scratch, linker, &mut code)?;
                    code.extend([W::I32Const(1), W::I32Sub, W::Return, W::End]);
                }
                jar_identity(self, linker, &mut code)?;
                field(url, 1, 0, &mut code);
                code.extend([W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty)]);
                let hash = virtual_call(Builtin::String, "hashCode", "()I", linker)?;
                field(url, 2, 0, &mut code);
                code.push(W::Call(hash));
                ordinary::source_string(url, 0, &mut code);
                code.extend([
                    W::Call(hash),
                    W::I32Add,
                    W::I32Const(1),
                    W::I32Sub,
                    W::Return,
                    W::End,
                ]);
                code.extend([W::LocalGet(0), cast, entry]);
            }
            Self::Equals | Self::SameFile => {
                code.extend([
                    W::LocalGet(1),
                    W::RefTestNonNull(HeapType::Concrete(class)),
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                    W::I32Const(0),
                    W::Return,
                    W::End,
                ]);
                jar_identity(self, linker, &mut code)?;
                field(url, 1, 0, &mut code);
                code.extend([W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty)]);
                let equals =
                    virtual_call(Builtin::String, "equals", "(Ljava/lang/Object;)Z", linker)?;
                field(url, 1, 0, &mut code);
                field(url, 1, 1, &mut code);
                code.extend([W::Call(equals), W::Return, W::End]);
                field(url, 1, 1, &mut code);
                code.extend([
                    W::RefIsNull,
                    W::LocalGet(0),
                    cast.clone(),
                    entry.clone(),
                    W::LocalGet(1),
                    cast,
                    entry,
                    W::I32Eq,
                    W::I32And,
                ]);
            }
        }
        if ordinary {
            locals.resize(locals.len().max(3), PAYLOAD);
            locals.extend(ordinary::LOCALS);
        }
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}

// Indexed resources and URLs reconstructed from a context use different
// storage. Compare their public components so both directions agree.
fn jar_identity<R: Read + Seek>(
    method: UrlMethod,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let getter = |name, linker: &mut Linker<R>| {
        virtual_call(Builtin::Url, name, "()Ljava/lang/String;", linker)
    };
    let equals = virtual_call(Builtin::String, "equals", "(Ljava/lang/Object;)Z", linker)?;
    let protocol = getter("getProtocol", linker)?;
    code.extend([
        W::Call(concat::word("jar", linker)),
        W::LocalGet(0),
        W::Call(protocol),
        W::Call(equals),
    ]);
    if matches!(method, UrlMethod::SameFile) {
        code.extend([
            W::Call(concat::word("unjw", linker)),
            W::LocalGet(0),
            W::Call(protocol),
            W::Call(equals),
            W::I32Or,
        ]);
    }
    if !matches!(method, UrlMethod::HashCode) && linker.classes.separate_application_loader() {
        code.extend([
            W::Call(concat::word("nested", linker)),
            W::LocalGet(0),
            W::Call(protocol),
            W::Call(equals),
            W::I32Or,
        ]);
    }
    code.push(W::If(BlockType::Empty));
    let address = getter(
        if matches!(method, UrlMethod::SameFile) {
            "getFile"
        } else {
            "toExternalForm"
        },
        linker,
    )?;
    code.extend([W::LocalGet(0), W::Call(address)]);
    if matches!(method, UrlMethod::HashCode) {
        code.push(W::Call(virtual_call(
            Builtin::String,
            "hashCode",
            "()I",
            linker,
        )?));
    } else {
        code.extend([W::LocalGet(1), W::Call(address), W::Call(equals)]);
        if matches!(method, UrlMethod::SameFile) {
            code.extend([
                W::LocalGet(0),
                W::Call(protocol),
                W::LocalGet(1),
                W::Call(protocol),
                W::Call(equals),
                W::I32And,
            ]);
        }
    }
    code.extend([W::Return, W::End]);
    Ok(())
}

pub(in crate::wasm::bytecode) fn indexed_url<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let url = linker.builtin_instance(Builtin::Url);
    code.extend([
        W::RefNull(NULL_REF),
        W::RefNull(NULL_REF),
        W::RefNull(NULL_REF),
        W::RefNull(NULL_REF),
        W::StructNew(url),
    ]);
}

pub(super) fn is_zip_resource<R: Read + Seek>(
    url: u32,
    entry: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let class = linker.classes.load_builtin(Builtin::Url);
    field(class, 0, url, code);
    code.extend([
        W::LocalTee(entry),
        W::I32Const(0),
        W::I32GeS,
        W::If(BlockType::Result(ValType::I32)),
    ]);
    linker.resource_table()?.zip_resource(entry, code);
    code.extend([W::Else, W::I32Const(0), W::End]);
    Ok(())
}

pub(super) fn mark_zip_resource<R: Read + Seek>(
    url: u32,
    entry: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    is_zip_resource(url, entry, linker, code)?;
    let class = linker.classes.load_builtin(Builtin::Url);
    code.extend([
        W::If(BlockType::Empty),
        W::LocalGet(url),
        W::RefCastNonNull(HeapType::Concrete(class)),
        W::Call(concat::word("jar", linker)),
        W::StructSet {
            struct_type_index: class,
            field_index: 2,
        },
        W::End,
    ]);
    Ok(())
}

fn http_default_port<R: Read + Seek>(
    url: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let matches = virtual_call(
        Builtin::String,
        "equalsIgnoreCase",
        "(Ljava/lang/String;)Z",
        linker,
    )?;
    for (scheme, port) in [("http", 80), ("https", 443)] {
        code.push(W::Call(concat::word(scheme, linker)));
        field(url, 2, 0, code);
        code.extend([
            W::Call(matches),
            W::If(BlockType::Result(ValType::I32)),
            W::I32Const(port),
            W::Else,
        ]);
    }
    code.extend([W::I32Const(-1), W::End, W::End]);
    Ok(())
}

pub(in crate::wasm::bytecode) fn location_url<R: Read + Seek>(
    address: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let (protocol, path) = address.split_once(':').expect("code source protocol");
    let url = linker.builtin_instance(Builtin::Url);
    // Boot exposes these roots through URLClassLoader.getURLs(). Store the
    // complete spec in the same slot as URL(String) for the nested handler.
    let (entry, source) = if address.starts_with("jar:nested:") {
        (ordinary::ENTRY, address)
    } else {
        (-1, path)
    };
    code.push(W::I32Const(entry));
    for text in [address, protocol, source] {
        let (_, literal) = linker.string_literal(&text.encode_utf16().collect::<Vec<_>>());
        code.push(W::Call(literal));
    }
    code.push(W::RefNull(NULL_REF));
    code.push(W::StructNew(url));
}

fn connection_url(class: u32) -> [W<'static>; 2] {
    [
        W::RefCastNonNull(HeapType::Concrete(class)),
        W::StructGet {
            struct_type_index: class,
            field_index: 0,
        },
    ]
}

impl Table {
    pub(in crate::wasm::bytecode) fn jrt_length(self, entry: u32, code: &mut Vec<W<'static>>) {
        self.int(self.entries, entry, 1, code);
    }

    // Test virtual directories without building or materializing a second index.
    // Leave the lower bound in scratch for directory enumeration.
    pub(in crate::wasm::bytecode) fn jrt_prefix<R: Read + Seek>(
        self,
        prefix: u32,
        scratch: u32,
        l: &mut Linker<R>,
        c: &mut Vec<W<'static>>,
    ) -> Result<()> {
        self.entries.init(self.ints, c);
        let (low, high, mid, slot, entry) =
            (scratch, scratch + 1, scratch + 2, scratch + 3, scratch + 4);
        let starts = virtual_call(Builtin::String, "startsWith", "(Ljava/lang/String;)Z", l)?;
        let compare = virtual_call(Builtin::String, "compareTo", "(Ljava/lang/String;)I", l)?;
        c.extend([
            W::I32Const(0),
            W::LocalSet(low),
            W::I32Const(self.url_count),
            W::LocalSet(high),
            W::Block(BlockType::Empty),
            W::Loop(BlockType::Empty),
            W::LocalGet(low),
            W::LocalGet(high),
            W::I32GeU,
            W::BrIf(1),
            W::LocalGet(low),
            W::LocalGet(high),
            W::I32Add,
            W::I32Const(1),
            W::I32ShrU,
            W::LocalTee(mid),
            W::I32Const(self.url_index),
            W::I32Add,
            W::LocalSet(slot),
        ]);
        self.int(self.entries, slot, 0, c);
        c.push(W::LocalSet(entry));
        self.url_address(entry, true, c);
        c.extend([
            W::LocalGet(prefix),
            W::Call(compare),
            W::I32Const(0),
            W::I32LtS,
            W::If(BlockType::Empty),
            W::LocalGet(mid),
            W::I32Const(1),
            W::I32Add,
            W::LocalSet(low),
            W::Else,
            W::LocalGet(mid),
            W::LocalSet(high),
            W::End,
            W::Br(0),
            W::End,
            W::End,
            W::LocalGet(low),
            W::I32Const(self.url_count),
            W::I32LtU,
            W::If(BlockType::Result(ValType::I32)),
            W::LocalGet(low),
            W::I32Const(self.url_index),
            W::I32Add,
            W::LocalSet(slot),
        ]);
        self.int(self.entries, slot, 0, c);
        c.push(W::LocalSet(entry));
        self.url_address(entry, true, c);
        c.extend([
            W::LocalGet(prefix),
            W::Call(starts),
            W::Else,
            W::I32Const(0),
            W::End,
        ]);
        Ok(())
    }

    pub(in crate::wasm::bytecode) fn jrt_next(self, index: u32, c: &mut Vec<W<'static>>) {
        // Used inside a block/loop pair. Stop before crossing the index end.
        c.extend([
            W::LocalGet(index),
            W::I32Const(self.url_count),
            W::I32GeU,
            W::BrIf(1),
            W::LocalGet(index),
            W::I32Const(self.url_index),
            W::I32Add,
            W::LocalSet(index + 1),
        ]);
        self.int(self.entries, index + 1, 0, c);
        c.push(W::LocalSet(index + 1));
        self.url_address(index + 1, true, c);
        c.extend([
            W::LocalGet(index),
            W::I32Const(1),
            W::I32Add,
            W::LocalSet(index),
        ]);
    }
}
