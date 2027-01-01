//! Shared Java RowSet properties, parameter records and synchronization providers.
mod api;
mod params;
mod spi;
use super::{
    Body, Value,
    boxing::Primitive,
    collections::{self, Class as Coll},
    concat,
    documents::{cast, field, nonnull, throw, virtual_call},
    exceptions::{self, Builtin, PAYLOAD},
    instant::static_call,
    link::Linker,
    sql,
};
use crate::java::classfile::{ABSTRACT, FINAL, MethodRef, PROTECTED, PUBLIC, STATIC, SYNCHRONIZED};
use Class::*;
use anyhow::Result;
pub(super) use spi::{Globals, current_snapshot};
use std::io::{Read, Seek};
use wasm_encoder::{BlockType, Instruction as W, ValType};
use crate::wasm::bytecode::NIL;
const INT: ValType = ValType::I32;
const ERROR: Builtin = Builtin::Sql(sql::Class::Exception);
const UNSUPPORTED: Builtin = Builtin::Sql(sql::Class::FeatureNotSupported);
const MAP: Builtin = Builtin::Collections(Coll::Map);
const LIST: Builtin = Builtin::Collections(Coll::ArrayList);
const BASE: Builtin = Builtin::RowBase(Base);

pub(super) const COMMAND: u32 = 4;
pub(super) const URL: u32 = 5;
pub(super) const SOURCE: u32 = 6;
pub(super) const USER: u32 = 7;
pub(super) const PASSWORD: u32 = 8;
pub(super) const TYPE: u32 = 9;
pub(super) const DELETED: u32 = 10;
pub(super) const TIMEOUT: u32 = 11;
pub(super) const MAX_ROWS: u32 = 12;
pub(super) const MAX_FIELD: u32 = 13;
pub(super) const CONCURRENCY: u32 = 14;
pub(super) const READ_ONLY: u32 = 15;
pub(super) const ESCAPE: u32 = 16;
pub(super) const ISOLATION: u32 = 17;
pub(super) const DIRECTION: u32 = 18;
pub(super) const FETCH_SIZE: u32 = 19;
pub(super) const TYPE_MAP: u32 = 20;
pub(super) const LISTENERS: u32 = 21;
pub(super) const PARAMS: u32 = 22;
pub(super) const CONFLICTS: u32 = BASE_FIELDS.len() as u32;
pub(super) const CONFLICT_CURSOR: u32 = CONFLICTS + 1;
pub(super) const SNAPSHOTS: u32 = CONFLICTS + 2;
pub(super) const WRITE_CONTEXT: u32 = CONFLICTS + 4;
pub(super) const LABELS: u32 = CONFLICTS + 3;
pub(super) const BASE_FIELDS: &[ValType] = &[
    PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, INT, INT, INT,
    INT, INT, INT, INT, INT, INT, INT, INT, PAYLOAD, PAYLOAD, PAYLOAD,
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Class {
    Base,
    Factory,
    Provider,
    FactoryError,
    ProviderError,
    ProviderImpl,
    ResolverImpl,
    Reader,
    Writer,
    XmlReader,
    XmlWriter,
}
impl Class {
    pub(super) const ALL: &[Self] = &[
        Base,
        Factory,
        Provider,
        FactoryError,
        ProviderError,
        ProviderImpl,
        ResolverImpl,
        Reader,
        Writer,
        XmlReader,
        XmlWriter,
    ];
    pub(super) fn name(self) -> &'static str {
        match self {
            Base => "javax/sql/rowset/BaseRowSet",
            Factory => "javax/sql/rowset/spi/SyncFactory",
            Provider => "javax/sql/rowset/spi/SyncProvider",
            FactoryError => "javax/sql/rowset/spi/SyncFactoryException",
            ProviderError => "javax/sql/rowset/spi/SyncProviderException",
            ProviderImpl => "unjw/internal/SyncProvider",
            ResolverImpl => "unjw/internal/SyncResolver",
            Reader => "unjw/internal/RowSetReader",
            Writer => "unjw/internal/RowSetWriter",
            XmlReader => "com/sun/rowset/internal/WebRowSetXmlReader",
            XmlWriter => "com/sun/rowset/internal/WebRowSetXmlWriter",
        }
    }
    pub(super) fn parent(self) -> Builtin {
        match self {
            ProviderImpl => Builtin::RowBase(Provider),
            FactoryError | ProviderError => ERROR,
            ResolverImpl => BASE,
            _ => Builtin::Object,
        }
    }
    pub(super) fn access(self) -> u16 {
        match self {
            Base | Provider => PUBLIC | ABSTRACT,
            Reader | Writer | ProviderImpl | ResolverImpl => FINAL,
            _ => PUBLIC,
        }
    }
    pub(super) fn since(self) -> u16 {
        8
    }
    pub(super) fn interfaces(self) -> Vec<Builtin> {
        match self {
            Base => vec![Builtin::Serializable, Builtin::Cloneable],
            ResolverImpl => vec![contract("javax/sql/rowset/spi/SyncResolver")],
            Reader => vec![contract("javax/sql/RowSetReader")],
            Writer => vec![contract("javax/sql/RowSetWriter")],
            XmlReader => vec![contract("javax/sql/rowset/spi/XmlReader"), Builtin::Serializable],
            XmlWriter => vec![contract("javax/sql/rowset/spi/XmlWriter"), Builtin::Serializable],
            _ => vec![],
        }
    }
    pub(super) fn fields(self) -> &'static [ValType] {
        match self {
            Base => BASE_FIELDS,
            ProviderImpl => &[PAYLOAD, INT, PAYLOAD, PAYLOAD],
            ProviderError => &[PAYLOAD],
            ResolverImpl => &[PAYLOAD, INT, PAYLOAD, PAYLOAD, PAYLOAD],
            _ => &[],
        }
    }
}

fn contract(name: &str) -> Builtin {
    Builtin::by_name(name).expect("JDBC contract")
}

#[derive(Clone, Copy)]
pub(super) struct Method(Class, &'static str, &'static str);
impl Method {
    pub(super) fn signatures(owner: Class) -> impl Iterator<Item = (&'static str, &'static str)> {
        api::entries(owner)
            .iter()
            .copied()
            .filter(move |(n, _)| owner != ProviderImpl || *n != "<init>")
    }
    pub(super) fn find(owner: Class, n: &str, d: &str) -> Option<Self> {
        let (n, d) = Self::signatures(owner).find(|&(a, b)| (n, d) == (a, b))?;
        Some(Self(owner, n, d))
    }
    pub(super) fn access(self) -> u16 {
        match (self.0, self.1) {
            (
                Base,
                "initParams" | "notifyCursorMoved" | "notifyRowChanged" | "notifyRowSetChanged",
            ) => PROTECTED,
            (Provider, "<init>") => PUBLIC,
            (Provider, _) => PUBLIC | ABSTRACT,
            (Factory, "registerProvider" | "unregisterProvider" | "setJNDIContext") => {
                PUBLIC | STATIC | SYNCHRONIZED
            }
            (Factory, _) => PUBLIC | STATIC,
            _ => PUBLIC,
        }
    }
    pub(super) fn since(self) -> u16 {
        8
    }
    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        l: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        let c = &mut code;
        let locals = match self.0 {
            Base => base(self, class, l, c)?,
            Provider => {
                if self.1 != "<init>" {
                    c.push(W::Unreachable)
                }
                vec![]
            }
            _ => spi::emit(self, class, l, c)?,
        };
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}

pub(super) fn method_exceptions(owner: &str, name: &str, _desc: &str) -> &'static [&'static str] {
    match owner {
        "javax/sql/rowset/BaseRowSet"
            if !matches!(
                name,
                "<init>"
                    | "initParams"
                    | "addRowSetListener"
                    | "removeRowSetListener"
                    | "getCommand"
                    | "getDataSourceName"
                    | "getUsername"
                    | "setUsername"
                    | "getPassword"
                    | "setPassword"
                    | "isReadOnly"
                    | "setReadOnly"
                    | "getTransactionIsolation"
                    | "getTypeMap"
                    | "setTypeMap"
            ) =>
        {
            &["java/sql/SQLException"]
        }
        "javax/sql/rowset/spi/SyncFactory" if !matches!(name, "getSyncFactory" | "setLogger") => {
            &["javax/sql/rowset/spi/SyncFactoryException"]
        }
        "javax/sql/rowset/spi/SyncProvider"
            if matches!(name, "getDataSourceLock" | "setDataSourceLock") =>
        {
            &["javax/sql/rowset/spi/SyncProviderException"]
        }
        _ => &[],
    }
}
fn literal<R: Read + Seek>(s: &str, l: &mut Linker<R>) -> W<'static> {
    W::Call(concat::word(s, l))
}
fn store(class: u32, slot: u32) -> W<'static> {
    W::StructSet {
        struct_type_index: class,
        field_index: slot,
    }
}
fn set(class: u32, slot: u32, val: W<'static>, c: &mut Vec<W<'static>>) {
    c.extend([W::LocalGet(0), cast(class), val, store(class, slot)])
}
fn fail<R: Read + Seek>(kind: Builtin, msg: &str, l: &mut Linker<R>, c: &mut Vec<W<'static>>) {
    c.extend([NIL, NIL, literal(msg, l)]);
    finish_error(kind, l, c)
}
fn finish_error<R: Read + Seek>(kind: Builtin, l: &mut Linker<R>, c: &mut Vec<W<'static>>) {
    // Throwable flags and trace, then SQLException state, vendor and next.
    c.extend([W::I32Const(0), NIL, NIL, W::I32Const(0), NIL]);
    if kind == Builtin::RowBase(ProviderError) {
        c.push(NIL)
    }
    c.extend([W::StructNew(l.exception(kind)), W::Throw(exceptions::TAG)])
}
pub(super) fn reject<R: Read + Seek>(msg: &str, l: &mut Linker<R>, c: &mut Vec<W<'static>>) {
    c.push(W::If(BlockType::Empty));
    fail(ERROR, msg, l, c);
    c.push(W::End)
}
fn reject_number<R: Read + Seek>(
    class: u32,
    msg: &str,
    value: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    c.extend([
        W::If(BlockType::Empty),
        NIL,
        NIL,
        literal(msg, l),
        W::LocalGet(value),
        W::Call(static_call(
            class,
            Builtin::Wrapper(Primitive::Int),
            "toString",
            "(I)Ljava/lang/String;",
            l,
        )?),
        W::Call(l.concatenate_strings(2)),
    ]);
    finish_error(ERROR, l, c);
    c.push(W::End);
    Ok(())
}
fn create_collection<R: Read + Seek>(
    class: u32,
    slot: u32,
    kind: Builtin,
    scratch: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let (ty, init) = collections::constructor(class, kind, "()V", l)?;
    c.extend([W::StructNewDefault(ty), W::LocalTee(scratch), W::Call(init)]);
    set(class, slot, W::LocalGet(scratch), c);
    Ok(())
}

fn base<R: Read + Seek>(
    m: Method,
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let Method(_, name, desc) = m;
    let key = name
        .strip_prefix("get")
        .or_else(|| name.strip_prefix("set"))
        .or_else(|| name.strip_prefix("is"))
        .unwrap_or("");
    let slot = match key {
        "Command" => COMMAND,
        "Url" => URL,
        "DataSourceName" => SOURCE,
        "Username" => USER,
        "Password" => PASSWORD,
        "Type" => TYPE,
        "ShowDeleted" => DELETED,
        "QueryTimeout" => TIMEOUT,
        "MaxRows" => MAX_ROWS,
        "MaxFieldSize" => MAX_FIELD,
        "Concurrency" => CONCURRENCY,
        "ReadOnly" => READ_ONLY,
        "EscapeProcessing" => ESCAPE,
        "TransactionIsolation" => ISOLATION,
        "FetchDirection" => DIRECTION,
        "FetchSize" => FETCH_SIZE,
        "TypeMap" => TYPE_MAP,
        _ => u32::MAX,
    };
    match name {
        "<init>" => {
            for (slot, v) in [
                (TYPE, 1004),
                (CONCURRENCY, 1008),
                (ESCAPE, 1),
                (DIRECTION, 1000),
            ] {
                set(class, slot, W::I32Const(v), c)
            }
            create_collection(class, LISTENERS, LIST, 1, l, c)?;
            return Ok(vec![PAYLOAD]);
        }
        "addRowSetListener" | "removeRowSetListener" => {
            field(class, LISTENERS, 0, c);
            c.extend([
                W::LocalGet(1),
                W::Call(virtual_call(
                    LIST,
                    if name.starts_with("add") {
                        "add"
                    } else {
                        "remove"
                    },
                    "(Ljava/lang/Object;)Z",
                    l,
                )?),
                W::Drop,
            ])
        }
        "notifyCursorMoved" | "notifyRowChanged" | "notifyRowSetChanged" => {
            return notify(name, class, l, c);
        }
        _ if slot == u32::MAX => return params::emit(name, desc, class, l, c),
        _ if !name.starts_with("set") => field(class, slot, 0, c),
        _ => {
            match slot {
                COMMAND | URL | SOURCE => {
                    c.extend([
                        W::LocalGet(1),
                        W::RefIsNull,
                        W::I32Eqz,
                        W::If(BlockType::Empty),
                        W::LocalGet(1),
                        literal("", l),
                        W::Call(l.string_equals()),
                    ]);
                    reject(
                        match slot {
                            COMMAND => {
                                "Invalid command string detected. Cannot be of length less than 0"
                            }
                            URL => "Invalid url string detected. Cannot be of length less than 1",
                            _ => "DataSource name cannot be empty string",
                        },
                        l,
                        c,
                    );
                    if slot == COMMAND {
                        field(class, PARAMS, 0, c);
                        c.push(W::RefIsNull);
                        reject("Set initParams() before setCommand", l, c);
                        field(class, PARAMS, 0, c);
                        c.push(W::Call(virtual_call(MAP, "clear", "()V", l)?));
                    }
                    set(class, slot, W::LocalGet(1), c);
                    c.push(W::End);
                    if slot != URL {
                        set(class, slot, W::LocalGet(1), c)
                    }
                    if slot != COMMAND {
                        set(class, if slot == URL { SOURCE } else { URL }, NIL, c)
                    }
                    return Ok(vec![]);
                }
                TYPE | CONCURRENCY | ISOLATION | DIRECTION => {
                    let (values, msg): (&[i32], _) = match slot {
                        TYPE => (
                            &[1003, 1004, 1005],
                            "Invalid type of RowSet set. Must be either ResultSet.TYPE_FORWARD_ONLY or ResultSet.TYPE_SCROLL_INSENSITIVE or ResultSet.TYPE_SCROLL_SENSITIVE.",
                        ),
                        CONCURRENCY => (
                            &[1007, 1008],
                            "Invalid concurrency set. Must be either ResultSet.CONCUR_READ_ONLY or ResultSet.CONCUR_UPDATABLE.",
                        ),
                        ISOLATION => (
                            &[0, 1, 2, 4, 8],
                            "Invalid transaction isolation set. Must be either Connection.TRANSACTION_NONE or Connection.TRANSACTION_READ_UNCOMMITTED or Connection.TRANSACTION_READ_COMMITTED or Connection.TRANSACTION_REPEATABLE_READ or Connection.TRANSACTION_SERIALIZABLE",
                        ),
                        _ => (&[1000, 1001, 1002], "Invalid Fetch Direction"),
                    };
                    for (i, &value) in values.iter().enumerate() {
                        c.extend([W::LocalGet(1), W::I32Const(value), W::I32Ne]);
                        if i > 0 {
                            c.push(W::I32And)
                        }
                    }
                    if slot == DIRECTION {
                        c.extend([
                            W::LocalGet(0),
                            W::Call(virtual_call(BASE, "getType", "()I", l)?),
                            W::I32Const(1003),
                            W::I32Eq,
                            W::LocalGet(1),
                            W::I32Const(1000),
                            W::I32Ne,
                            W::I32And,
                            W::I32Or,
                        ])
                    }
                    reject(msg, l, c);
                }
                MAX_ROWS | MAX_FIELD | TIMEOUT | FETCH_SIZE => {
                    c.extend([W::LocalGet(1), W::I32Const(0), W::I32LtS]);
                    if slot == FETCH_SIZE {
                        let max = virtual_call(BASE, "getMaxRows", "()I", l)?;
                        c.extend([
                            W::LocalGet(0),
                            W::Call(max),
                            W::I32Const(0),
                            W::I32Ne,
                            W::LocalGet(1),
                            W::LocalGet(0),
                            W::Call(max),
                            W::I32GtS,
                            W::I32And,
                            W::I32Or,
                        ]);
                    }
                    reject_number(
                        class,
                        match slot {
                            MAX_ROWS => "Invalid max row size set. Cannot be of value: ",
                            MAX_FIELD => "Invalid max field size set. Cannot be of value: ",
                            TIMEOUT => "Invalid query timeout value set. Cannot be of value: ",
                            _ => "Invalid fetch size set. Cannot be of value: ",
                        },
                        1,
                        l,
                        c,
                    )?;
                    if slot == MAX_ROWS {
                        c.extend([
                            W::LocalGet(1),
                            W::LocalGet(0),
                            W::Call(virtual_call(BASE, "getFetchSize", "()I", l)?),
                            W::I32LtS,
                        ]);
                        reject(
                            "Invalid max row size set. Cannot be less than the fetchSize.",
                            l,
                            c,
                        );
                    }
                }
                _ => {}
            }
            set(class, slot, W::LocalGet(1), c)
        }
    }
    Ok(vec![])
}
fn notify<R: Read + Seek>(
    name: &str,
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let row = l.classes.load_builtin(contract("javax/sql/RowSet"));
    c.push(W::LocalGet(0));
    l.type_test(row, c);
    c.push(W::I32Eqz);
    reject(
        "The class extending abstract class BaseRowSet must implement javax.sql.RowSet or one of it's sub-interfaces.",
        l,
        c,
    );
    let event = contract("javax/sql/RowSetEvent");
    let (event, create) = collections::constructor(class, event, "(Ljavax/sql/RowSet;)V", l)?;
    let callback = match name {
        "notifyCursorMoved" => "cursorMoved",
        "notifyRowChanged" => "rowChanged",
        _ => "rowSetChanged",
    };
    let iter = Builtin::Collections(Coll::Iterator);
    field(class, LISTENERS, 0, c);
    c.extend([
        W::Call(virtual_call(LIST, "iterator", "()Ljava/util/Iterator;", l)?),
        W::LocalSet(1),
        W::StructNewDefault(event),
        W::LocalTee(2),
        W::LocalGet(0),
        W::Call(create),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(1),
        W::Call(virtual_call(iter, "hasNext", "()Z", l)?),
        W::I32Eqz,
        W::BrIf(1),
        W::LocalGet(1),
        W::Call(virtual_call(iter, "next", "()Ljava/lang/Object;", l)?),
        W::LocalSet(3),
    ]);
    nonnull(3, l, c);
    c.extend([
        W::LocalGet(3),
        W::LocalGet(2),
        W::Call(virtual_call(
            contract("javax/sql/RowSetListener"),
            callback,
            "(Ljavax/sql/RowSetEvent;)V",
            l,
        )?),
        W::Br(0),
        W::End,
        W::End,
    ]);
    Ok(vec![PAYLOAD; 3])
}
