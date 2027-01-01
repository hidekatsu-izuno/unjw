//! Lazily expose the live page to EL consumers in custom tag handlers.
use super::super::emit::{cast, set};
use super::*;
use Class::*;

const EL: Builtin = Builtin::Servlet(ElContext);
const COMPOSITE: Builtin = Builtin::Servlet(ElCompositeResolver);
const JSP: Builtin = Builtin::Servlet(JspContext);
const PAGE: Builtin = Builtin::Servlet(PageContext);
// Inherited ELContext fields precede the page resolver and variable mapper.
const RESOLVER: u32 = 6;
const VARIABLES: u32 = 7;
const PAGE_OWNER: u32 = 8;
const FUNCTIONS: u32 = 9;
// Field on TagContext, also set when no ELContext has been requested yet.
pub(super) const EVALUATED: u32 = 3;
pub(super) const STRICT_EL: u32 = 4;

pub(super) fn context<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let context = l.builtin_instance(Builtin::Servlet(PageEl));
    let scoped = l.builtin_instance(Builtin::Servlet(PageResolver));
    let resolver = l.builtin_instance(COMPOSITE);
    let jsp = l.classes.load_builtin(JSP);
    c.extend(get(class, 2, 0));
    c.extend([
        W::LocalTee(1),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::StructNewDefault(context),
        W::LocalTee(1),
        W::Call(l.class_mirror(jsp).1),
        W::LocalGet(0),
        W::Call(virtual_call(
            EL,
            "putContext",
            "(Ljava/lang/Class;Ljava/lang/Object;)V",
            l,
        )?),
        W::StructNewDefault(resolver),
        W::LocalSet(2),
        W::StructNewDefault(scoped),
        W::LocalTee(3),
        cast(scoped),
        W::LocalGet(0),
        set(scoped, 0),
        W::LocalGet(1),
        W::Call(l.class_mirror(scoped).1),
        W::LocalGet(3),
        W::Call(virtual_call(
            EL,
            "putContext",
            "(Ljava/lang/Class;Ljava/lang/Object;)V",
            l,
        )?),
    ]);
    // JSP 4.0 §2.10: implicit names precede application resolvers. The latter
    // can still intercept scoped attributes and properties of resolved objects.
    let add = virtual_call(COMPOSITE, "add", "(Ljakarta/el/ELResolver;)V", l)?;
    c.extend([
        W::LocalGet(2),
        W::StructNewDefault(l.builtin_instance(Builtin::Servlet(JspImplicitResolver))),
        W::Call(add),
    ]);
    super::super::jsp_factory::connect(l, c)?;
    c.extend([W::LocalGet(2), W::LocalGet(3), W::Call(add)]);
    for ty in [
        ElMapResolver,
        ElBundleResolver,
        ElListResolver,
        ElArrayResolver,
        ElRecordResolver,
        ElBeanResolver,
        JspScopedResolver,
        JspImportResolver,
        JspNotFoundResolver,
    ] {
        c.extend([
            W::LocalGet(2),
            W::StructNewDefault(l.builtin_instance(Builtin::Servlet(ty))),
            W::Call(add),
        ]);
    }
    c.extend([
        W::LocalGet(1),
        cast(context),
        W::LocalGet(2),
        set(context, RESOLVER),
        W::LocalGet(1),
        cast(context),
        W::LocalGet(0),
        set(context, PAGE_OWNER),
        W::LocalGet(0),
        cast(class),
        W::LocalGet(1),
        set(class, 2),
    ]);
    // Keep creation lazy. Listeners and third-party expression factories
    // see the same page-specific flag as the compiled identifier lookup.
    let not_found = l.classes.load_builtin(Builtin::Servlet(JspNotFoundResolver));
    c.extend(get(class, STRICT_EL, 0));
    c.extend([
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(1),
        W::Call(l.class_mirror(not_found).1),
    ]);
    c.extend(get(class, STRICT_EL, 0));
    c.extend([
        W::Call(virtual_call(
            EL,
            "putContext",
            "(Ljava/lang/Class;Ljava/lang/Object;)V",
            l,
        )?),
        W::End,
    ]);
    super::super::jsp_factory::notify(class, l, c)?;
    c.extend([W::End, W::LocalGet(1)]);
    let mut locals = vec![PAYLOAD; 6];
    locals.extend([ValType::I32; 2]);
    Ok(locals)
}

pub(in super::super) fn emit<R: Read + Seek>(
    class: u32,
    method: &MethodRef,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let name = method.name.as_str();
    if name == "getFunctionMapper" {
        let owner = l.classes.load_builtin(Builtin::Servlet(TagContext));
        let functions = l.builtin_instance(Builtin::Servlet(PageFunctions));
        // Jasper starts with an empty mapper. An ordinary EL evaluation
        // replaces it with the expression's null mapper on this page.
        c.extend(get(class, PAGE_OWNER, 0));
        c.extend([
            cast(owner),
            W::StructGet {
                struct_type_index: owner,
                field_index: EVALUATED,
            },
            W::If(BlockType::Empty),
            W::RefNull(NULL_REF),
            W::Return,
            W::End,
        ]);
        c.extend(get(class, FUNCTIONS, 0));
        c.extend([
            W::RefIsNull,
            W::If(BlockType::Empty),
            W::LocalGet(0),
            cast(class),
            W::StructNewDefault(functions),
            set(class, FUNCTIONS),
            W::End,
        ]);
        c.extend(get(class, FUNCTIONS, 0));
        return Ok(vec![]);
    }
    if name == "getVariableMapper" {
        let vars = l.builtin_instance(Builtin::Servlet(PageVariables));
        c.extend(get(class, VARIABLES, 0));
        c.extend([
            W::RefIsNull,
            W::If(BlockType::Empty),
            W::LocalGet(0),
            cast(class),
            W::StructNewDefault(vars),
            set(class, VARIABLES),
            W::End,
        ]);
        c.extend(get(class, VARIABLES, 0));
        return Ok(vec![]);
    }
    if matches!(name, "resolveVariable" | "setVariable") {
        if name == "resolveVariable" {
            c.extend(get(class, 0, 0));
            c.extend([
                W::RefIsNull,
                W::If(BlockType::Empty),
                W::RefNull(NULL_REF),
                W::Return,
                W::End,
            ]);
        }
        super::super::el::lazy_field(
            class,
            0,
            Builtin::Collections(collections::Class::HashMap),
            l,
            c,
        )?;
        c.push(W::LocalGet(1));
        if name == "resolveVariable" {
            c.push(W::Call(virtual_call(MAP, "get", GET, l)?));
        } else {
            c.extend([
                W::LocalGet(2),
                W::Call(virtual_call(
                    MAP,
                    "put",
                    "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
                    l,
                )?),
            ]);
        }
        return Ok(vec![]);
    }
    // PageResolver supplies page-specific type and write semantics only.
    // Leave reads unresolved for the remaining standard resolvers.
    if name == "getValue" {
        c.push(W::RefNull(NULL_REF));
        return Ok(vec![]);
    }
    nonnull(1, l, c);
    let object = l.classes.load_builtin(Builtin::Object);
    if name == "getCommonPropertyType" {
        c.extend([
            W::LocalGet(2),
            W::RefIsNull,
            W::If(BlockType::Result(PAYLOAD)),
            W::Call(l.class_mirror(object).1),
            W::Else,
            W::RefNull(NULL_REF),
            W::End,
        ]);
        return Ok(vec![]);
    }
    c.extend([
        W::LocalGet(2),
        W::RefIsNull,
        W::I32Eqz,
        W::LocalGet(3),
        W::RefIsNull,
        W::I32Or,
        W::If(BlockType::Empty),
    ]);
    match name {
        "isReadOnly" => c.push(W::I32Const(0)),
        "setValue" => (),
        _ => c.push(W::RefNull(NULL_REF)),
    }
    c.extend([
        W::Return,
        W::End,
        W::LocalGet(1),
        W::LocalGet(2),
        W::LocalGet(3),
        W::Call(virtual_call(
            EL,
            "setPropertyResolved",
            "(Ljava/lang/Object;Ljava/lang/Object;)V",
            l,
        )?),
        W::LocalGet(3),
        W::Call(virtual_call(
            Builtin::Object,
            "toString",
            "()Ljava/lang/String;",
            l,
        )?),
        W::LocalSet(3),
    ]);
    let local = if name == "setValue" { 5 } else { 4 };
    match name {
        "isReadOnly" => c.push(W::I32Const(0)),
        "setValue" => {
            c.extend(get(class, 0, 0));
            c.extend([
                W::LocalGet(3),
                W::Call(virtual_call(
                    JSP,
                    "getAttributesScope",
                    "(Ljava/lang/String;)I",
                    l,
                )?),
                W::LocalSet(6),
            ]);
            c.extend(get(class, 0, 0));
            c.extend([
                W::LocalGet(3),
                W::LocalGet(4),
                W::LocalGet(6),
                W::I32Const(1),
                W::LocalGet(6),
                W::Select,
                W::Call(virtual_call(
                    JSP,
                    "setAttribute",
                    "(Ljava/lang/String;Ljava/lang/Object;I)V",
                    l,
                )?),
            ]);
            return Ok(vec![PAYLOAD, ValType::I32]);
        }
        _ => {
            c.extend(get(class, 0, 0));
            c.extend([
                W::LocalGet(3),
                W::Call(virtual_call(JSP, "findAttribute", ATTR, l)?),
            ]);
            if name == "getType" {
                c.extend([
                    W::LocalTee(local),
                    W::RefIsNull,
                    W::If(BlockType::Result(PAYLOAD)),
                    W::Call(l.class_mirror(object).1),
                    W::Else,
                    W::LocalGet(local),
                    W::Call(virtual_call(
                        Builtin::Object,
                        "getClass",
                        "()Ljava/lang/Class;",
                        l,
                    )?),
                    W::End,
                ]);
            }
        }
    }
    Ok(vec![PAYLOAD; 2])
}

pub(in crate::wasm::bytecode::servlet) const IMPLICIT: [(&str, &str); 11] = [
    ("pageContext", ""),
    ("pageScope", ""),
    ("requestScope", "RequestScope"),
    ("applicationScope", "ApplicationScope"),
    ("sessionScope", "SessionScope"),
    ("param", "ParameterMap"),
    ("paramValues", "ParameterValuesMap"),
    ("header", "HeaderMap"),
    ("headerValues", "HeaderValuesMap"),
    ("initParam", "InitParameterMap"),
    ("cookie", "CookieMap"),
];

pub(in crate::wasm::bytecode::servlet) fn implicit_value<R: Read + Seek>(
    class: u32,
    field: usize,
    cache: u32,
    local: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let (key, view) = IMPLICIT[field];
    let page = l.classes.load_builtin(Builtin::Servlet(TagContext));
    match key {
        "pageContext" => c.extend(get(class, 0, cache)),
        "pageScope" => {
            c.extend(get(class, 0, cache));
            c.extend([
                cast(page),
                W::StructGet {
                    struct_type_index: page,
                    field_index: 0,
                },
            ]);
        }
        _ => {
            let index = field as u32 - 1;
            c.extend(get(class, index, cache));
            c.extend([W::RefIsNull, W::If(BlockType::Empty)]);
            let path = format!("unjw/pages/{view}");
            c.extend(get(class, 0, cache));
            let (method, owner) = match key {
                "applicationScope" | "initParam" => {
                    ("getServletContext", "jakarta/servlet/ServletContext")
                }
                "sessionScope" => ("getSession", "jakarta/servlet/http/HttpSession"),
                _ => ("getRequest", "jakarta/servlet/http/HttpServletRequest"),
            };
            let desc = if method == "getRequest" {
                "()Ljakarta/servlet/ServletRequest;".to_string()
            } else {
                format!("()L{owner};")
            };
            c.extend([
                W::Call(virtual_call(PAGE, method, &desc, l)?),
                W::LocalSet(local),
            ]);
            if key == "cookie" {
                let target = MethodRef {
                    class: path,
                    name: "from".into(),
                    descriptor: "([Ljakarta/servlet/http/Cookie;)Ljava/util/Map;".into(),
                };
                c.extend([
                    W::LocalGet(local),
                    W::Call(virtual_call(
                        Builtin::Servlet(HttpRequest),
                        "getCookies",
                        "()[Ljakarta/servlet/http/Cookie;",
                        l,
                    )?),
                    W::Call(l.call(class, &target, false)?),
                    W::LocalSet(local),
                ]);
            } else {
                if key == "sessionScope" {
                    c.extend([W::LocalGet(local), W::RefIsNull, W::If(BlockType::Empty)]);
                    c.extend(get(class, 0, cache));
                    c.extend([
                        W::Call(virtual_call(
                            PAGE,
                            "getRequest",
                            "()Ljakarta/servlet/ServletRequest;",
                            l,
                        )?),
                        W::LocalSet(local),
                    ]);
                    scope_view(
                        class,
                        "unjw/pages/SessionlessScope",
                        "jakarta/servlet/http/HttpServletRequest",
                        local,
                        l,
                        c,
                    )?;
                    c.push(W::Else);
                }
                scope_view(class, &path, owner, local, l, c)?;
                if !key.ends_with("Scope") {
                    c.extend([
                        W::LocalGet(local),
                        W::Call(static_call(
                            class,
                            Builtin::Collections(collections::Class::Collections),
                            "unmodifiableMap",
                            "(Ljava/util/Map;)Ljava/util/Map;",
                            l,
                        )?),
                        W::LocalSet(local),
                    ]);
                }
                if key == "sessionScope" {
                    c.push(W::End);
                }
            }
            c.extend([
                W::LocalGet(cache),
                cast(class),
                W::LocalGet(local),
                set(class, index),
                W::End,
            ]);
            c.extend(get(class, index, cache));
        }
    }
    Ok(())
}

fn scope_view<R: Read + Seek>(
    class: u32,
    path: &str,
    owner: &str,
    local: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let ty = l.allocate(class, path)?;
    let ctor = MethodRef {
        class: path.into(),
        name: "<init>".into(),
        descriptor: format!("(L{owner};)V"),
    };
    let init = l
        .construct(class, &ctor, ty, ty)?
        .ok_or_else(|| anyhow::anyhow!("missing JSP view constructor {path}"))?;
    c.extend([
        l.new_object(ty),
        W::LocalTee(local + 1),
        W::LocalGet(local),
        W::Call(init),
        W::LocalGet(local + 1),
        W::LocalSet(local),
    ]);
    Ok(())
}
