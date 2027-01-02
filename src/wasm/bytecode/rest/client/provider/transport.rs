//! Use the guest HTTP stack, including its outbound access checks.
//! Never dispatch arbitrary URL handlers for a REST request.
use super::*;
const HTTP: &str = "java/net/HttpURLConnection";

const URL: &str = "java/net/URLConnection";
const ITER: &str = "java/util/Iterator";
const OBJ: &str = "()Ljava/lang/Object;";
const CONN: u32 = 1;
const CLIENT_REF: u32 = 2;
const REPLY: u32 = 3;
const KEY: u32 = 4;
const ENTRY: u32 = 5;
const OUTER: u32 = 6;
const INNER: u32 = 7;
const TMP: u32 = 8;
const STATUS: u32 = 9;
fn start<R: Read + Seek>(slot: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    c.extend([
        v(
            "java/lang/Iterable",
            "iterator",
            "()Ljava/util/Iterator;",
            l,
        )?,
        LocalSet(slot),
        Block(EMPTY),
        Loop(EMPTY),
        LocalGet(slot),
        v(ITER, "hasNext", "()Z", l)?,
        I32Eqz,
        BrIf(1),
        LocalGet(slot),
        v(ITER, "next", OBJ, l)?,
    ]);
    Ok(())
}
fn headers<R: Read + Seek>(outgoing: bool, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    c.push(v(MAP, "entrySet", "()Ljava/util/Set;", l)?);
    start(OUTER, l, c)?;
    // The null key in URLConnection represents the HTTP status line.
    c.extend([
        LocalTee(ENTRY),
        v("java/util/Map$Entry", "getKey", OBJ, l)?,
        LocalTee(KEY),
        RefIsNull,
        BrIf(0),
        LocalGet(ENTRY),
        v("java/util/Map$Entry", "getValue", OBJ, l)?,
    ]);
    start(INNER, l, c)?;
    c.extend([
        LocalSet(TMP),
        LocalGet(if outgoing { CONN } else { REPLY }),
        LocalGet(KEY),
        LocalGet(TMP),
    ]);
    if outgoing {
        header(false, l, c)?;
    } else {
        c.extend([super::request::header(l)?, Drop]);
    }
    c.extend([Br(0), End, End, Br(0), End, End]);
    Ok(())
}
const HC: &str = "java/net/http/HttpClient";
const CB: &str = "java/net/http/HttpClient$Builder";
const REQUEST: &str = "java/net/http/HttpRequest";
const BUILDER: &str = "java/net/http/HttpRequest$Builder";
const PUBLISHERS: &str = "java/net/http/HttpRequest$BodyPublishers";
const RES: &str = "java/net/http/HttpResponse";
const ENGINE: u32 = 22;

pub(super) fn close<R: Read + Seek>(id: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    if l.classes.target_release() >= 21 {
        field(id, 6, 0, c);
        c.extend([RefIsNull, I32Eqz, If(EMPTY)]);
        field(id, 6, 0, c);
        c.extend([v(HC, "shutdownNow", "()V", l)?, End]);
    }
    put(id, 6, [NULL], c);
    Ok(())
}

// Bind the snapshot before timeouts, output streams, authentication retries
// or redirects can establish the connection. Never change JSSE defaults.
fn legacy_tls<R: Read + Seek>(client: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    use crate::wasm::{archive_runtime::Import, bytecode::resource::HTTP_URL_STATE};
    let live = l.classes.load_builtin(Builtin::LiveHttpUrlConnection);
    let ssl = l.classes.load_builtin(builtin("javax/net/ssl/SSLContext"));
    c.extend([LocalGet(STATUS), If(EMPTY)]);
    field(client, 1, CLIENT_REF, c);
    c.extend([LocalTee(TMP), RefIsNull, I32Eqz, If(EMPTY), LocalGet(CONN)]);
    l.type_test(live, c);
    c.push(LocalGet(CONN));
    let https = l.classes.load_builtin(Builtin::LiveHttpsUrlConnection);
    l.type_test(https, c);
    c.push(I32Or);
    let live = l.classes.load_builtin(Builtin::HttpUrlConnection);
    c.extend([I32Eqz, If(EMPTY)]);
    throw(builtin("jakarta/ws/rs/ProcessingException"), l, c);
    c.push(End);
    field(live, HTTP_URL_STATE, CONN, c);
    c.push(RefAsNonNull);
    field(ssl, 0, TMP, c);
    c.extend([
        Call(l.import(Import::ConfigureHttpUrlTls)),
        I32Eqz,
        If(EMPTY),
    ]);
    throw(builtin("jakarta/ws/rs/ProcessingException"), l, c);
    c.extend([End, End, End]);
    Ok(())
}

fn options<R: Read + Seek>(id: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let client = l.classes.load_builtin(builtin(LIVE));
    let modern = l.classes.target_release() >= 11;
    // Never silently ignore a caller's TLS policy.
    c.extend([LocalGet(STATUS), If(EMPTY)]);
    field(client, 2, CLIENT_REF, c);
    c.extend([RefIsNull, I32Eqz, If(EMPTY)]);
    throw(builtin("jakarta/ws/rs/ProcessingException"), l, c);
    c.push(End);
    if modern {
        // Apply the JSSE getSocketFactory readiness check before the
        // HttpClient builder can inspect the context. Leave HTTP alone.
        let ssl = l.classes.load_builtin(builtin("javax/net/ssl/SSLContext"));
        field(client, 1, CLIENT_REF, c);
        c.extend([LocalTee(TMP), RefIsNull, I32Eqz, If(EMPTY)]);
        field(ssl, 0, TMP, c);
        c.extend([
            RefAsNonNull,
            Call(l.import(crate::wasm::archive_runtime::Import::TlsProtocols)),
            I32Eqz,
            If(EMPTY),
        ]);
        throw(builtin("jakarta/ws/rs/ProcessingException"), l, c);
        c.extend([End, End]);
    }
    c.push(End);
    if !modern {
        c.extend([
            LocalGet(ENTRY),
            v("java/net/URI", "toURL", "()Ljava/net/URL;", l)?,
            v(
                "java/net/URL",
                "openConnection",
                "()Ljava/net/URLConnection;",
                l,
            )?,
            LocalSet(CONN),
        ]);
        legacy_tls(client, l, c)?;
        for (slot, name) in [(3, "setConnectTimeout"), (4, "setReadTimeout")] {
            c.push(LocalGet(CONN));
            field(client, slot, CLIENT_REF, c);
            c.push(v(URL, name, "(I)V", l)?);
        }
        c.extend([
            LocalGet(CONN),
            LocalGet(filters::METHOD),
            v(HTTP, "setRequestMethod", "(Ljava/lang/String;)V", l)?,
        ]);
        return Ok(());
    }
    field(client, 6, CLIENT_REF, c);
    c.extend([
        LocalTee(ENGINE),
        RefIsNull,
        If(EMPTY),
        Call(static_call(
            id,
            builtin(HC),
            "newBuilder",
            "()Ljava/net/http/HttpClient$Builder;",
            l,
        )?),
        LocalSet(ENGINE),
    ]);
    field(client, 1, CLIENT_REF, c);
    c.extend([
        LocalTee(TMP),
        RefIsNull,
        I32Eqz,
        If(EMPTY),
        LocalGet(ENGINE),
        LocalGet(TMP),
        v(
            CB,
            "sslContext",
            "(Ljavax/net/ssl/SSLContext;)Ljava/net/http/HttpClient$Builder;",
            l,
        )?,
        Drop,
        End,
    ]);
    for (slot, owner, local, name) in [
        (3, CB, ENGINE, "connectTimeout"),
        (4, BUILDER, CONN, "timeout"),
    ] {
        field(client, slot, CLIENT_REF, c);
        c.extend([If(EMPTY), LocalGet(local)]);
        field(client, slot, CLIENT_REF, c);
        c.extend([
            I64ExtendI32S,
            Call(static_call(
                id,
                builtin("java/time/Duration"),
                "ofMillis",
                "(J)Ljava/time/Duration;",
                l,
            )?),
            v(owner, name, &format!("(Ljava/time/Duration;)L{owner};"), l)?,
            Drop,
            End,
        ]);
        if slot == 3 {
            c.extend([
                LocalGet(CLIENT_REF),
                cast(client),
                LocalGet(ENGINE),
                v(CB, "build", "()Ljava/net/http/HttpClient;", l)?,
                LocalTee(ENGINE),
                StructSet {
                    struct_type_index: client,
                    field_index: 6,
                },
                End,
                LocalGet(ENTRY),
                Call(static_call(
                    id,
                    builtin(REQUEST),
                    "newBuilder",
                    "(Ljava/net/URI;)Ljava/net/http/HttpRequest$Builder;",
                    l,
                )?),
                LocalSet(CONN),
            ]);
        }
    }
    Ok(())
}

fn header<R: Read + Seek>(replace: bool, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    if l.classes.target_release() >= 11 {
        c.extend([
            v(
                BUILDER,
                if replace { "setHeader" } else { "header" },
                "(Ljava/lang/String;Ljava/lang/String;)Ljava/net/http/HttpRequest$Builder;",
                l,
            )?,
            Drop,
        ]);
    } else {
        c.push(v(
            URL,
            if replace {
                "setRequestProperty"
            } else {
                "addRequestProperty"
            },
            "(Ljava/lang/String;Ljava/lang/String;)V",
            l,
        )?);
    }
    Ok(())
}
// The caller leaves the value on the stack and in data.
pub(super) fn encode<R: Read + Seek>(
    data: u32,
    mime: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let string = l.classes.load_builtin(Builtin::String);
    l.type_test(string, c);
    c.extend([
        If(EMPTY),
        LocalGet(data),
        LocalGet(mime),
        RefIsNull,
        If(REF),
        literal("UTF-8", l),
        Else,
    ]);
    part::charset(mime, l, c)?;
    c.extend([
        End,
        v("java/lang/String", "getBytes", "(Ljava/lang/String;)[B", l)?,
        LocalSet(data),
        Else,
        LocalGet(data),
    ]);
    let bytes = l.classes.load("[B")?;
    l.type_test(bytes, c);
    c.extend([I32Eqz, If(EMPTY)]);
    throw(builtin("jakarta/ws/rs/ProcessingException"), l, c);
    c.extend([End, End]);
    Ok(())
}
fn entity<R: Read + Seek>(id: u32, custom: bool, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    c.push(LocalGet(filters::BODY));
    c.extend([LocalTee(ENTRY), RefIsNull, I32Eqz, If(EMPTY)]);
    if custom {
        c.extend([LocalGet(bodies::BYTES), RefIsNull, If(EMPTY)]);
    }
    c.extend([
        LocalGet(ENTRY),
        v(
            ENTITY,
            "getMediaType",
            "()Ljakarta/ws/rs/core/MediaType;",
            l,
        )?,
        LocalTee(KEY),
        RefIsNull,
        I32Eqz,
        If(EMPTY),
        LocalGet(CONN),
        literal("Content-Type", l),
        LocalGet(KEY),
        Call(l.object_to_string()?),
    ]);
    header(true, l, c)?;
    c.extend([
        End,
        LocalGet(ENTRY),
        v(ENTITY, "getEntity", OBJ, l)?,
        LocalTee(TMP),
    ]);
    encode(TMP, KEY, l, c)?;
    if l.classes.may_supply_spi(registry::REQUEST_FILTER) {
        c.extend([
            LocalGet(filters::STREAM),
            RefIsNull,
            I32Eqz,
            If(EMPTY),
            LocalGet(filters::STREAM),
            LocalGet(TMP),
            v("java/io/OutputStream", "write", "([B)V", l)?,
        ]);
        filters::finish(TMP, l, c)?;
        c.push(End);
    }
    if custom {
        c.extend([Else, LocalGet(bodies::BYTES), LocalSet(TMP), End]);
    }
    if l.classes.target_release() >= 11 {
        c.extend([LocalGet(TMP),Call(static_call(id,builtin(PUBLISHERS),"ofByteArray","([B)Ljava/net/http/HttpRequest$BodyPublisher;",l)?), LocalSet(TMP), Else,
            Call(static_call(id,builtin(PUBLISHERS),"noBody","()Ljava/net/http/HttpRequest$BodyPublisher;",l)?),LocalSet(TMP),End,
            LocalGet(ENGINE),LocalGet(CONN),LocalGet(filters::METHOD),LocalGet(TMP),
            v(BUILDER,"method","(Ljava/lang/String;Ljava/net/http/HttpRequest$BodyPublisher;)Ljava/net/http/HttpRequest$Builder;",l)?,
            v(BUILDER,"build","()Ljava/net/http/HttpRequest;",l)?,
            Call(static_call(id,builtin("java/net/http/HttpResponse$BodyHandlers"),"ofInputStream","()Ljava/net/http/HttpResponse$BodyHandler;",l)?),
            v(HC,"send","(Ljava/net/http/HttpRequest;Ljava/net/http/HttpResponse$BodyHandler;)Ljava/net/http/HttpResponse;",l)?,LocalSet(CONN)]);
        return Ok(());
    }
    c.extend([
        LocalGet(CONN),
        I32Const(1),
        v(URL, "setDoOutput", "(Z)V", l)?,
        LocalGet(CONN),
        v(URL, "getOutputStream", "()Ljava/io/OutputStream;", l)?,
        LocalTee(ENTRY),
        LocalGet(TMP),
        v("java/io/OutputStream", "write", "([B)V", l)?,
        LocalGet(ENTRY),
        v("java/io/OutputStream", "close", "()V", l)?,
        End,
    ]);
    Ok(())
}
pub(super) fn emit<R: Read + Seek>(
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    field(id, 0, 0, c);
    c.push(LocalSet(TMP));
    let web = l.classes.load_builtin(builtin(WEB));
    field(web, 1, TMP, c);
    c.push(LocalSet(CLIENT_REF));
    exceptions::open_catch(c);
    filters::before(id, l, c)?;
    c.extend([
        LocalGet(filters::RESULT),
        RefIsNull,
        If(EMPTY),
        LocalGet(filters::ADDRESS),
        LocalTee(ENTRY),
        v("java/net/URI", "getScheme", STR, l)?,
        LocalSet(KEY),
    ]);
    for scheme in ["http", "https"] {
        c.extend([
            literal(scheme, l),
            LocalGet(KEY),
            v(
                "java/lang/String",
                "equalsIgnoreCase",
                "(Ljava/lang/String;)Z",
                l,
            )?,
        ]);
    }
    // The last comparison is HTTPS. Reuse the status local until the
    // response arrives, avoiding repeated checks on the same scheme.
    c.extend([LocalTee(STATUS), I32Or, I32Eqz, If(EMPTY)]);
    throw(INVALID, l, c);
    c.push(End);
    let modern = l.classes.target_release() >= 11;
    options(id, l, c)?;
    let extra = bodies::prepare(id, l, c)?;
    c.push(LocalGet(filters::HEADERS));
    c.push(v(
        RESPONSE,
        "getStringHeaders",
        "()Ljakarta/ws/rs/core/MultivaluedMap;",
        l,
    )?);
    headers(true, l, c)?;
    entity(id, !extra.is_empty(), l, c)?;
    c.extend([
        LocalGet(CONN),
        if modern {
            v(RES, "statusCode", "()I", l)?
        } else {
            v(HTTP, "getResponseCode", "()I", l)?
        },
        LocalTee(STATUS),
        Call(static_call(
            id,
            builtin(RESPONSE),
            "status",
            "(I)Ljakarta/ws/rs/core/Response$ResponseBuilder;",
            l,
        )?),
        LocalSet(REPLY),
        LocalGet(CONN),
    ]);
    if modern {
        c.extend([
            v(RES, "headers", "()Ljava/net/http/HttpHeaders;", l)?,
            v("java/net/http/HttpHeaders", "map", "()Ljava/util/Map;", l)?,
        ]);
    } else {
        c.push(v(URL, "getHeaderFields", "()Ljava/util/Map;", l)?);
    }
    headers(false, l, c)?;
    c.push(LocalGet(REPLY));
    if modern {
        c.extend([LocalGet(CONN), v(RES, "body", OBJ, l)?]);
    } else {
        c.extend([
            LocalGet(STATUS),
            I32Const(400),
            I32GeS,
            If(REF),
            LocalGet(CONN),
            v(HTTP, "getErrorStream", "()Ljava/io/InputStream;", l)?,
            Else,
            LocalGet(CONN),
            v(URL, "getInputStream", "()Ljava/io/InputStream;", l)?,
            End,
        ]);
    }
    c.extend([
        v(
            RB,
            "entity",
            "(Ljava/lang/Object;)Ljakarta/ws/rs/core/Response$ResponseBuilder;",
            l,
        )?,
        v(RB, "build", "()Ljakarta/ws/rs/core/Response;", l)?,
        LocalSet(filters::RESULT),
        End,
    ]);
    filters::after(l, c)?;
    bodies::attach(l, c)?;
    c.push(Return);
    exceptions::close_catch(c);
    c.push(LocalSet(TMP));
    if !modern {
        c.extend([
            LocalGet(CONN),
            RefIsNull,
            I32Eqz,
            If(EMPTY),
            LocalGet(CONN),
            v(HTTP, "disconnect", "()V", l)?,
            End,
        ]);
    }
    c.push(LocalGet(TMP));
    let io = l.classes.load_builtin(Builtin::IOException);
    l.type_test(io, c);
    if modern {
        c.push(LocalGet(TMP));
        let interrupted = l
            .classes
            .load_builtin(builtin("java/lang/InterruptedException"));
        l.type_test(interrupted, c);
        c.push(I32Or);
    }
    c.push(If(EMPTY));
    c.extend(exceptions::new_throwable(
        l.exception(builtin("jakarta/ws/rs/ProcessingException")),
        LocalGet(TMP),
        NULL,
        true,
    ));
    c.extend([
        Throw(exceptions::TAG),
        End,
        LocalGet(TMP),
        Throw(exceptions::TAG),
    ]);
    let mut locals = vec![PAYLOAD; 8];
    locals.push(ValType::I32);
    locals.extend([PAYLOAD; 13]);
    locals.extend(extra);
    Ok(locals)
}
