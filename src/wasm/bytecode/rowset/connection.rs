//! CachedRowSetReader: execute through guest JDBC interfaces. Only a
//! connection acquired by the reader is owned by this operation.
mod writer;
pub(in crate::wasm::bytecode) use writer::resolve_conflict;
use super::*;
use crate::wasm::bytecode::exceptions;

const CON: &str = "java/sql/Connection";
const PREP: &str = "java/sql/PreparedStatement";
const STMT: &str = "java/sql/Statement";
const DB: u32 = 2;
const COMMAND: u32 = 3;
const STATEMENT: u32 = 4;
const CURSOR: u32 = 5;
const PARAMS: u32 = 6;
const INDEX: u32 = 7;
const TOTAL: u32 = 8;
const PARAM: u32 = 9;
const VALUE: u32 = 10;
const SECOND: u32 = 11;
const THIRD: u32 = 12;
const ERROR: u32 = 13;
const CAUSE: u32 = 14;

fn call<R: Read + Seek>(
    owner: &str,
    name: &str,
    desc: &str,
    l: &mut Linker<R>,
) -> Result<W<'static>> {
    Ok(W::Call(virtual_call(api(owner), name, desc, l)?))
}
fn ignore_sql<R: Read + Seek>(
    ops: impl IntoIterator<Item = W<'static>>,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) {
    c.push(W::Block(BlockType::Empty));
    exceptions::open_catch(c);
    c.extend(ops);
    c.push(W::Br(2));
    exceptions::close_catch(c);
    c.extend([
        W::LocalTee(CAUSE),
        W::RefTestNonNull(HeapType::Concrete(l.builtin_instance(SQL))),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(CAUSE),
        W::Throw(exceptions::TAG),
        W::End,
        W::End,
    ]);
}

pub(super) fn emit<R: Read + Seek>(
    m: Method,
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let Method(_, name, desc) = m;
    if name == "acceptChanges" {
        return writer::emit(desc, class, l, c);
    }
    if name != "execute" {
        field(class, CONNECTION, 0, c);
        if desc != "()V" {
            c.push(W::LocalGet(1));
        }
        c.push(call(CON, name, desc, l)?);
        return Ok(vec![]);
    }
    if desc == "()V" {
        c.extend([
            W::LocalGet(0),
            NIL,
            call(CACHE, "execute", "(Ljava/sql/Connection;)V", l)?,
        ]);
        return Ok(vec![]);
    }
    threads::store(class, 0, CONNECTION, W::LocalGet(1), c);
    field(class, rowbase::COMMAND, 0, c);
    c.extend([W::LocalTee(COMMAND), W::RefIsNull]);
    reject(l, c);
    c.extend([
        W::LocalGet(1),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
    ]);
    connect(class, l, c)?;
    c.extend([
        W::Else,
        W::LocalGet(1),
        W::End,
        W::LocalTee(DB),
        W::RefIsNull,
    ]);
    reject(l, c);

    c.push(W::Block(BlockType::Empty));
    exceptions::open_catch(c);
    // execute(Connection) borrows the caller's transaction. Only a
    // connection acquired by the row set may be configured or committed.
    c.extend([W::LocalGet(1), W::RefIsNull, W::If(BlockType::Empty)]);
    let mut isolation = vec![W::LocalGet(DB)];
    field(class, rowbase::ISOLATION, 0, &mut isolation);
    isolation.push(call(CON, "setTransactionIsolation", "(I)V", l)?);
    ignore_sql(isolation, l, c);
    c.push(W::End);
    c.extend([
        W::LocalGet(DB),
        W::LocalGet(COMMAND),
        call(
            CON,
            "prepareStatement",
            "(Ljava/lang/String;)Ljava/sql/PreparedStatement;",
            l,
        )?,
        W::LocalTee(STATEMENT),
        W::RefIsNull,
    ]);
    reject(l, c);
    bind(l, c)?;
    for (method, slot) in [
        ("setMaxRows", rowbase::MAX_ROWS),
        ("setMaxFieldSize", rowbase::MAX_FIELD),
        ("setEscapeProcessing", rowbase::ESCAPE),
        ("setQueryTimeout", rowbase::TIMEOUT),
    ] {
        c.push(W::LocalGet(STATEMENT));
        field(class, slot, 0, c);
        c.push(call(
            STMT,
            method,
            if slot == rowbase::ESCAPE {
                "(Z)V"
            } else {
                "(I)V"
            },
            l,
        )?);
    }
    c.extend([
        W::LocalGet(COMMAND),
        W::Call(virtual_call(
            Builtin::String,
            "toLowerCase",
            "()Ljava/lang/String;",
            l,
        )?),
        W::Call(concat::word("select", l)),
        W::Call(virtual_call(
            Builtin::String,
            "indexOf",
            "(Ljava/lang/String;)I",
            l,
        )?),
        W::I32Const(0),
        W::I32GeS,
        W::If(BlockType::Empty),
        W::LocalGet(STATEMENT),
        call(PREP, "executeQuery", "()Ljava/sql/ResultSet;", l)?,
        W::LocalSet(CURSOR),
        W::LocalGet(0),
        W::LocalGet(CURSOR),
        call(CACHE, "populate", "(Ljava/sql/ResultSet;)V", l)?,
        W::LocalGet(CURSOR),
        NIL,
        W::LocalSet(CURSOR),
        call(RESULT, "close", "()V", l)?,
        W::Else,
        W::LocalGet(STATEMENT),
        call(PREP, "executeUpdate", "()I", l)?,
        W::Drop,
        W::End,
        W::LocalGet(STATEMENT),
        NIL,
        W::LocalSet(STATEMENT),
        call(STMT, "close", "()V", l)?,
    ]);
    c.extend([W::LocalGet(1), W::RefIsNull, W::If(BlockType::Empty)]);
    ignore_sql([W::LocalGet(DB), call(CON, "commit", "()V", l)?], l, c);
    c.push(W::End);
    c.push(W::Br(2));
    exceptions::close_catch(c);
    c.push(W::LocalSet(ERROR));
    for (local, owner) in [(CURSOR, RESULT), (STATEMENT, STMT)] {
        c.extend([
            W::LocalGet(local),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
        ]);
        ignore_sql([W::LocalGet(local), call(owner, "close", "()V", l)?], l, c);
        c.push(W::End);
    }
    c.extend([
        W::End,
        W::LocalGet(1),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(ERROR),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    ignore_sql(
        [
            W::LocalGet(DB),
            call(CON, "getAutoCommit", "()Z", l)?,
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::LocalGet(DB),
            call(CON, "rollback", "()V", l)?,
            W::End,
        ],
        l,
        c,
    );
    c.push(W::End);
    ignore_sql([W::LocalGet(DB), call(CON, "close", "()V", l)?], l, c);
    c.extend([
        W::End,
        W::LocalGet(ERROR),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(ERROR),
        W::Throw(exceptions::TAG),
        W::End,
        W::LocalGet(1),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(DB),
        call(CON, "getMetaData", "()Ljava/sql/DatabaseMetaData;", l)?,
        call("java/sql/DatabaseMetaData", "locatorsUpdateCopy", "()Z", l)?,
        W::Drop,
        W::End,
    ]);
    Ok(vec![
        PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, I, I, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD,
        PAYLOAD, PAYLOAD,
    ])
}

fn bind<R: Read + Seek>(l: &mut Linker<R>, c: &mut Vec<W<'static>>) -> Result<()> {
    let array = l.classes.load(ROW)?;
    let number = W::Call(virtual_call(Builtin::Number, "intValue", "()I", l)?);
    let prefix = [
        W::LocalGet(STATEMENT),
        W::LocalGet(INDEX),
        W::I32Const(1),
        W::I32Add,
    ];
    c.extend([
        W::LocalGet(0),
        W::Call(virtual_call(BASE, "getParams", "()[Ljava/lang/Object;", l)?),
        W::LocalTee(PARAMS),
        cast(array),
        W::ArrayLen,
        W::LocalSet(TOTAL),
    ]);
    begin(INDEX, TOTAL, c);
    c.extend([
        W::LocalGet(PARAMS),
        cast(array),
        W::LocalGet(INDEX),
        W::ArrayGet(array),
        W::LocalTee(PARAM),
        W::RefTestNonNull(HeapType::Concrete(array)),
        W::If(BlockType::Empty),
    ]);
    for len in [2, 3] {
        c.extend([
            W::LocalGet(PARAM),
            cast(array),
            W::ArrayLen,
            W::I32Const(len),
            W::I32Eq,
            W::If(BlockType::Empty),
        ]);
        for i in 0..len {
            c.extend([
                W::LocalGet(PARAM),
                cast(array),
                W::I32Const(i),
                W::ArrayGet(array),
                W::LocalSet(VALUE + i as u32),
            ]);
        }
        c.extend([W::LocalGet(VALUE), W::RefIsNull, W::If(BlockType::Empty)]);
        c.extend(prefix.clone());
        c.extend([W::LocalGet(SECOND), number.clone()]);
        if len == 3 {
            c.push(W::LocalGet(THIRD));
        }
        c.extend([
            call(
                PREP,
                "setNull",
                if len == 3 {
                    "(IILjava/lang/String;)V"
                } else {
                    "(II)V"
                },
                l,
            )?,
            W::Else,
        ]);
        if len == 2 {
            for (ty, method, desc) in [
                (
                    "java/io/Reader",
                    "setCharacterStream",
                    "(ILjava/io/Reader;I)V",
                ),
                (
                    "java/sql/Date",
                    "setDate",
                    "(ILjava/sql/Date;Ljava/util/Calendar;)V",
                ),
                (
                    "java/sql/Time",
                    "setTime",
                    "(ILjava/sql/Time;Ljava/util/Calendar;)V",
                ),
                (
                    "java/sql/Timestamp",
                    "setTimestamp",
                    "(ILjava/sql/Timestamp;Ljava/util/Calendar;)V",
                ),
            ] {
                c.extend([
                    W::LocalGet(VALUE),
                    W::RefTestNonNull(HeapType::Concrete(l.builtin_instance(api(ty)))),
                    W::If(BlockType::Empty),
                ]);
                c.extend(prefix.clone());
                c.extend([W::LocalGet(VALUE), W::LocalGet(SECOND)]);
                if method == "setCharacterStream" {
                    c.push(number.clone());
                }
                c.extend([call(PREP, method, desc, l)?, W::Else]);
            }
            c.extend(prefix.clone());
            c.extend([
                W::LocalGet(VALUE),
                W::LocalGet(SECOND),
                number.clone(),
                call(PREP, "setObject", "(ILjava/lang/Object;I)V", l)?,
                W::End,
                W::End,
                W::End,
                W::End,
            ]);
        } else {
            c.extend([
                W::LocalGet(VALUE),
                W::RefTestNonNull(HeapType::Concrete(l.builtin_instance(Builtin::InputStream))),
                W::If(BlockType::Empty),
            ]);
            for (i, method) in ["setUnicodeStream", "setBinaryStream", "setAsciiStream"]
                .into_iter()
                .enumerate()
            {
                c.extend([
                    W::LocalGet(THIRD),
                    number.clone(),
                    W::I32Const(i as i32),
                    W::I32Eq,
                    W::If(BlockType::Empty),
                ]);
                c.extend(prefix.clone());
                c.extend([
                    W::LocalGet(VALUE),
                    W::LocalGet(SECOND),
                    number.clone(),
                    call(PREP, method, "(ILjava/io/InputStream;I)V", l)?,
                    W::End,
                ]);
            }
            c.push(W::End);
            c.extend(prefix.clone());
            c.extend([
                W::LocalGet(VALUE),
                W::LocalGet(SECOND),
                number.clone(),
                W::LocalGet(THIRD),
                number.clone(),
                call(PREP, "setObject", "(ILjava/lang/Object;II)V", l)?,
            ]);
        }
        c.extend([W::End, W::Else]);
    }
    c.extend(prefix.clone());
    c.extend([
        W::LocalGet(PARAM),
        call(PREP, "setObject", "(ILjava/lang/Object;)V", l)?,
        W::End,
        W::End,
        W::Else,
    ]);
    c.extend(prefix);
    c.extend([
        W::LocalGet(PARAM),
        call(PREP, "setObject", "(ILjava/lang/Object;)V", l)?,
        W::End,
    ]);
    end(INDEX, c);
    Ok(())
}

// JdbcRowSet retains its statement and live result until close.
const LIVE_STMT: u32 = START + 16;
const LIVE_RS: u32 = START + 17;
fn connect<R: Read + Seek>(class: u32, l: &mut Linker<R>, c: &mut Vec<W<'static>>) -> Result<()> {
    field(class, rowbase::SOURCE, 0, c);
    c.extend([W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty)]);
    throw(UNSUPPORTED, l, c);
    c.push(W::End);
    field(class, rowbase::URL, 0, c);
    c.push(W::RefIsNull);
    reject(l, c);
    for slot in [rowbase::URL, rowbase::USER, rowbase::PASSWORD] {
        field(class, slot, 0, c);
    }
    c.extend([W::Call(static_call(
        class,
        Builtin::Sql(sql::Class::DriverManager),
        "getConnection",
        "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)Ljava/sql/Connection;",
        l,
    )?)]);
    Ok(())
}

fn ensure_connection<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    field(class, CONNECTION, 0, c);
    c.extend([
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(0),
        cast(class),
    ]);
    connect(class, l, c)?;
    c.extend([set(class, CONNECTION), W::End]);
    Ok(())
}

pub(super) fn live<R: Read + Seek>(
    m: Method,
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let Method(_, name, desc) = m;
    match name {
        "execute" => {
            ensure_connection(class, l, c)?;
            field(class, CONNECTION, 0, c);
            c.push(W::LocalSet(DB));
            field(class, rowbase::TYPE_MAP, 0, c);
            c.extend([
                W::LocalTee(PARAM),
                W::RefIsNull,
                W::I32Eqz,
                W::If(BlockType::Empty),
                W::LocalGet(DB),
                W::LocalGet(PARAM),
                call(CON, "setTypeMap", "(Ljava/util/Map;)V", l)?,
                W::End,
                W::LocalGet(DB),
            ]);
            field(class, rowbase::COMMAND, 0, c);
            c.extend([
                W::I32Const(1004),
                W::I32Const(1008),
                call(
                    CON,
                    "prepareStatement",
                    "(Ljava/lang/String;II)Ljava/sql/PreparedStatement;",
                    l,
                )?,
                W::LocalTee(STATEMENT),
                W::RefIsNull,
            ]);
            reject(l, c);
            threads::store(class, 0, LIVE_STMT, W::LocalGet(STATEMENT), c);
            for (prop, slot) in [
                ("setEscapeProcessing", rowbase::ESCAPE),
                ("setMaxFieldSize", rowbase::MAX_FIELD),
                ("setMaxRows", rowbase::MAX_ROWS),
                ("setQueryTimeout", rowbase::TIMEOUT),
            ] {
                let mut body = vec![W::LocalGet(STATEMENT)];
                field(class, slot, 0, &mut body);
                body.push(call(
                    STMT,
                    prop,
                    if slot == rowbase::ESCAPE {
                        "(Z)V"
                    } else {
                        "(I)V"
                    },
                    l,
                )?);
                ignore_sql(body, l, c);
            }
            bind(l, c)?;
            c.extend([
                W::LocalGet(0),
                cast(class),
                W::LocalGet(STATEMENT),
                call(PREP, "executeQuery", "()Ljava/sql/ResultSet;", l)?,
                set(class, LIVE_RS),
            ]);
            cursor::notify(class, "notifyRowSetChanged", l, c)?;
            return Ok(vec![
                PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, I, I, PAYLOAD, PAYLOAD,
                PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD,
            ]);
        }
        "close" => {
            for (slot, owner) in [(LIVE_RS, RESULT), (LIVE_STMT, STMT), (CONNECTION, CON)] {
                field(class, slot, 0, c);
                c.extend([W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty)]);
                field(class, slot, 0, c);
                c.extend([call(owner, "close", "()V", l)?, W::End]);
            }
        }
        "commit" | "rollback" | "getAutoCommit" | "setAutoCommit" => {
            if name.ends_with("AutoCommit") {
                ensure_connection(class, l, c)?;
            }
            field(class, CONNECTION, 0, c);
            if !desc.starts_with("()") {
                c.push(W::LocalGet(1));
            }
            c.push(call(CON, name, desc, l)?);
            if name == "commit" {
                field(class, CONNECTION, 0, c);
                c.extend([
                    call(CON, "getHoldability", "()I", l)?,
                    W::I32Const(1),
                    W::I32Ne,
                    W::If(BlockType::Empty),
                ]);
                threads::store(class, 0, LIVE_RS, NIL, c);
                c.push(W::End);
            } else if name == "rollback" && desc == "()V" {
                threads::store(class, 0, LIVE_RS, NIL, c);
            }
        }
        "getShowDeleted" => c.push(W::I32Const(0)),
        "getRowSetWarnings" => c.push(NIL),
        _ if contract(RESULT).method(name, desc).is_some()
            || contract("java/sql/Wrapper").method(name, desc).is_some() =>
        {
            field(class, LIVE_RS, 0, c);
            c.push(W::RefIsNull);
            reject(l, c);
            field(class, LIVE_RS, 0, c);
            for i in 1..=l.signature(desc)?.params.len() as u32 {
                c.push(W::LocalGet(i));
            }
            c.push(call(RESULT, name, desc, l)?);
            match name {
                "next" | "previous" | "first" | "last" | "absolute" | "relative"
                | "beforeFirst" | "afterLast" => cursor::notify(class, "notifyCursorMoved", l, c)?,
                "insertRow" | "deleteRow" | "updateRow" => {
                    cursor::notify(class, "notifyRowChanged", l, c)?
                }
                _ => {}
            }
        }
        _ => throw(UNSUPPORTED, l, c),
    }
    Ok(vec![])
}
