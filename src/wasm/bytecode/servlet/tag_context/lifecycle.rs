//! Page contexts created by JspFactory share TagContext's live servlet scopes.
use super::super::emit::{cast, set};
use super::*;

pub(super) const PUT: &str = "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;";

pub(super) fn initialize<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    // Arguments are servlet, request, response, error URL, needsSession,
    // buffer size and autoFlush. Keep implicit properties separate from the
    // mutable page scope, including when the application removes jspOut.
    const CONFIG: u32 = 8;
    const APP: u32 = 9;
    const SESSION: u32 = 10;
    const OUT: u32 = 11;
    let (map, init) = collections::constructor(
        class,
        Builtin::Collections(collections::Class::HashMap),
        "()V",
        l,
    )?;
    for slot in [0, 1] {
        c.extend([
            W::LocalGet(0),
            cast(class),
            W::StructNewDefault(map),
            W::LocalTee(CONFIG),
            W::Call(init),
            W::LocalGet(CONFIG),
            set(class, slot),
        ]);
    }
    c.extend([
        W::LocalGet(1),
        W::Call(virtual_method(
            class,
            Class::Servlet,
            "getServletConfig",
            "()Ljakarta/servlet/ServletConfig;",
            l,
        )?),
        W::LocalTee(CONFIG),
        W::Call(virtual_method(
            class,
            Class::Config,
            "getServletContext",
            "()Ljakarta/servlet/ServletContext;",
            l,
        )?),
        W::LocalSet(APP),
        W::LocalGet(5),
        W::If(BlockType::Empty),
        W::LocalGet(2),
        W::Call(virtual_method(
            class,
            Class::HttpRequest,
            "getSession",
            "()Ljakarta/servlet/http/HttpSession;",
            l,
        )?),
        W::LocalTee(SESSION),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    c.extend(exceptions::throw_new(
        l.exception(Builtin::IllegalStateException),
    ));
    c.extend([W::End, W::End]);
    let writer = l.builtin_instance(Builtin::Servlet(Class::PageWriter));
    let init = l
        .construct(
            class,
            &MethodRef {
                class: Class::PageWriter.name().into(),
                name: "<init>".into(),
                descriptor: "(IZLjava/io/Writer;)V".into(),
            },
            writer,
            writer,
        )?
        .expect("page writer constructor");
    c.extend([
        W::StructNewDefault(writer),
        W::LocalTee(OUT),
        W::LocalGet(6),
        W::I32Const(-1),
        W::I32Eq,
        W::If(BlockType::Result(ValType::I32)),
        W::I32Const(8192),
        W::Else,
        W::LocalGet(6),
        W::End,
        W::LocalGet(7),
        W::LocalGet(3),
        W::Call(virtual_method(
            class,
            Class::Response,
            "getWriter",
            "()Ljava/io/PrintWriter;",
            l,
        )?),
        W::Call(init),
    ]);
    let put = virtual_call(MAP, "put", PUT, l)?;
    for (name, key, local) in [
        ("Page", "page", 1),
        ("Request", "request", 2),
        ("Response", "response", 3),
        ("Config", "servletConfig", CONFIG),
        ("Application", "servletContext", APP),
        ("Out", "out", OUT),
        ("Session", "session", SESSION),
        ("PageContext", "pageContext", 0),
    ] {
        if local == SESSION {
            c.extend([W::LocalGet(5), W::If(BlockType::Empty)]);
        }
        for (slot, attr) in [
            (0, format!("jakarta.servlet.jsp.jsp{name}")),
            (1, key.to_owned()),
        ] {
            c.extend(get(class, slot, 0));
            c.extend([
                W::Call(word(&attr, l)),
                W::LocalGet(local),
                W::Call(put),
                W::Drop,
            ]);
        }
        if local == SESSION {
            c.push(W::End);
        }
    }
    c.extend(get(class, 1, 0));
    c.extend([
        W::Call(word("baseOut", l)),
        W::LocalGet(OUT),
        W::Call(put),
        W::Drop,
    ]);
    c.extend(get(class, 1, 0));
    c.extend([
        W::Call(word("errorPageURL", l)),
        W::LocalGet(4),
        W::Call(put),
        W::Drop,
    ]);
    Ok(vec![PAYLOAD; 4])
}

pub(super) fn release<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    c.extend(get(class, 1, 0));
    c.extend([W::RefIsNull, W::If(BlockType::Empty), W::Return, W::End]);
    source(class, "baseOut", l, c)?;
    c.extend([
        W::LocalTee(1),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(1),
        W::Call(virtual_method(class, Class::PageWriter, "drain", "()V", l)?),
        W::End,
    ]);
    for slot in [0, 1, 2, page_el::STRICT_EL] {
        c.extend([
            W::LocalGet(0),
            cast(class),
            W::RefNull(NULL_REF),
            set(class, slot),
        ]);
    }
    c.extend([
        W::LocalGet(0),
        cast(class),
        W::I32Const(0),
        set(class, page_el::EVALUATED),
    ]);
    Ok(vec![PAYLOAD])
}

// The generated page and factory-created contexts share the dispatcher's
// exception attributes, including restoration after nested error pages.
pub(super) fn handle_exception<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    nonnull(1, l, c);
    source(class, "errorPageURL", l, c)?;
    c.extend([
        W::LocalTee(4),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(4),
        W::Call(virtual_call(Builtin::String, "isEmpty", "()Z", l)?),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(1),
        W::LocalSet(3),
    ]);
    source(class, "request", l, c)?;
    c.push(W::LocalSet(1));
    source(class, "response", l, c)?;
    c.push(W::LocalSet(2));
    let get = virtual_method(class, Class::Request, "getAttribute", ATTR, l)?;
    let mut locals = vec![PAYLOAD; 3];
    locals.extend(super::super::page_error::forward(class, get, l, c)?);
    c.extend([W::Return, W::End, W::End]);
    let servlet = Builtin::Servlet(Class::Exception);
    // Jasper unwraps JSP and EL exceptions with a cause before it
    // considers the general unchecked-exception rule.
    for kind in [Class::JspException, Class::ElException] {
        c.push(W::LocalGet(1));
        let ty = l.classes.load_builtin(Builtin::Servlet(kind));
        l.type_test(ty, c);
    }
    c.extend([
        W::I32Or,
        W::If(BlockType::Empty),
        W::LocalGet(1),
        W::Call(virtual_call(
            Builtin::Throwable,
            "getCause",
            "()Ljava/lang/Throwable;",
            l,
        )?),
        W::LocalTee(2),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(1),
        W::Call(virtual_call(
            Builtin::Object,
            "getClass",
            "()Ljava/lang/Class;",
            l,
        )?),
        W::Call(virtual_call(
            Builtin::Class,
            "getName",
            "()Ljava/lang/String;",
            l,
        )?),
        W::Call(word(": ", l)),
        W::LocalGet(1),
        W::Call(virtual_call(
            Builtin::Throwable,
            "getMessage",
            "()Ljava/lang/String;",
            l,
        )?),
        W::LocalTee(3),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        W::Call(word("null", l)),
        W::Else,
        W::LocalGet(3),
        W::End,
        W::Call(l.concatenate_strings(3)),
        W::LocalSet(3),
    ]);
    c.extend(exceptions::new_throwable(
        l.exception(servlet),
        W::LocalGet(2),
        W::LocalGet(3),
        true,
    ));
    c.extend([W::Throw(exceptions::TAG), W::End, W::End]);
    for kind in [Builtin::IOException, servlet, Builtin::RuntimeException] {
        c.push(W::LocalGet(1));
        let ty = l.classes.load_builtin(kind);
        l.type_test(ty, c);
        c.extend([
            W::If(BlockType::Empty),
            W::LocalGet(1),
            W::Throw(exceptions::TAG),
            W::End,
        ]);
    }
    let ty = l.builtin_instance(servlet);
    let init = l
        .construct(
            class,
            &MethodRef {
                class: Class::Exception.name().into(),
                name: "<init>".into(),
                descriptor: "(Ljava/lang/Throwable;)V".into(),
            },
            ty,
            ty,
        )?
        .expect("ServletException(Throwable)");
    c.extend([
        W::StructNewDefault(ty),
        W::LocalTee(2),
        W::LocalGet(1),
        W::Call(init),
        W::LocalGet(2),
        W::Throw(exceptions::TAG),
    ]);
    Ok(locals)
}
