use super::*;
pub(super) fn header<R: Read + Seek>(l: &mut Linker<R>) -> Result<W<'static>> {
    v(
        RB,
        "header",
        "(Ljava/lang/String;Ljava/lang/Object;)Ljakarta/ws/rs/core/Response$ResponseBuilder;",
        l,
    )
}
pub(super) fn emit<R: Read + Seek>(
    owner: &str,
    name: &str,
    desc: &str,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    field(id, 0, 0, c);
    let web = l.classes.load_builtin(builtin(WEB));
    c.extend([
        cast(web),
        StructGet {
            struct_type_index: web,
            field_index: 1,
        },
    ]);
    check_open(l, c);
    let args = desc.split(')').next().unwrap().matches(';').count() as u32;
    let typed =
        desc.contains("Ljava/lang/Class;") || desc.contains("Ljakarta/ws/rs/core/GenericType;");
    if name == "property" {
        return filters::property(id, if owner == CALL { 4 } else { 2 }, name, l, c);
    }
    if owner == CALL {
        if name == "submit" {
            return asynchronous::submit(desc, id, l, c);
        }
        if name != "invoke" {
            throw(Builtin::UnsupportedOperationException, l, c);
            return Ok(vec![]);
        }
        if !typed {
            return transport::emit(id, l, c);
        }
        c.extend([
            LocalGet(0),
            v(INVOCATION, "invoke", "()Ljakarta/ws/rs/core/Response;", l)?,
            LocalSet(2),
        ]);
        // Invoking with Response.class always returns the entire response,
        // including on a non-success status.
        part::raw_type(1, desc, l, c)?;
        let resp = l.classes.load_builtin(builtin(RESPONSE));
        c.extend([
            Call(l.class_mirror(resp).1),
            RefEq,
            If(EMPTY),
            LocalGet(2),
            Return,
            End,
            LocalGet(2),
            v(RESPONSE, "getStatus", "()I", l)?,
            I32Const(200),
            I32Sub,
            I32Const(100),
            I32GeU,
            If(EMPTY),
        ]);
        let (err, init) = constructor(
            id,
            builtin("jakarta/ws/rs/WebApplicationException"),
            "(Ljakarta/ws/rs/core/Response;)V",
            l,
        )?;
        c.extend([
            StructNewDefault(err),
            LocalTee(3),
            LocalGet(2),
            Call(init),
            LocalGet(3),
            Throw(exceptions::TAG),
            End,
            LocalGet(2),
            LocalGet(1),
            v(RESPONSE, "readEntity", desc, l)?,
        ]);
        return Ok(vec![PAYLOAD; 2]);
    }
    match name {
        "header" | "headers" | "cacheControl" | "cookie" => {
            field(id, 1, 0, c);
            if name == "headers" {
                c.extend([LocalGet(1),v(RB,"replaceAll","(Ljakarta/ws/rs/core/MultivaluedMap;)Ljakarta/ws/rs/core/Response$ResponseBuilder;",l)?]);
            } else {
                match name {
                    "header" => c.extend([LocalGet(1), LocalGet(2)]),
                    "cacheControl" => c.extend([literal("Cache-Control", l), LocalGet(1)]),
                    _ => {
                        c.push(literal("Cookie", l));
                        if args == 1 {
                            c.push(LocalGet(1));
                        } else {
                            c.extend([
                                LocalGet(1),
                                literal("=", l),
                                LocalGet(2),
                                Call(l.concatenate_strings(3)),
                            ]);
                        }
                    }
                }
                c.push(header(l)?);
            }
            c.extend([Drop, LocalGet(0)]);
        }
        "accept" | "acceptLanguage" | "acceptEncoding" => {
            let key = match name {
                "accept" => "Accept",
                "acceptLanguage" => "Accept-Language",
                _ => "Accept-Encoding",
            };
            let arr = l.classes.reference_array().expect("REST accept array");
            nonnull_with(1, INVALID, l, c);
            c.extend([
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(2),
                LocalGet(1),
                cast(arr),
                ArrayLen,
                I32GeU,
                BrIf(1),
            ]);
            field(id, 1, 0, c);
            c.extend([
                literal(key, l),
                LocalGet(1),
                cast(arr),
                LocalGet(2),
                ArrayGet(arr),
            ]);
            if desc.contains("Locale;") {
                c.push(v("java/util/Locale", "toLanguageTag", STR, l)?);
            }
            c.extend([
                header(l)?,
                Drop,
                LocalGet(2),
                I32Const(1),
                I32Add,
                LocalSet(2),
                Br(0),
                End,
                End,
                LocalGet(0),
            ]);
            return Ok(vec![ValType::I32]);
        }
        "build" | "buildGet" | "buildPost" | "buildPut" | "buildDelete" => {
            field(id, 0, 0, c);
            field(id, 1, 0, c);
            c.extend([
                v(
                    RB,
                    "clone",
                    "()Ljakarta/ws/rs/core/Response$ResponseBuilder;",
                    l,
                )?,
                v(RB, "build", "()Ljakarta/ws/rs/core/Response;", l)?,
            ]);
            if name == "build" {
                nonnull_with(1, INVALID, l, c);
                c.push(LocalGet(1));
            } else {
                c.push(literal(&name[5..].to_ascii_uppercase(), l));
            }
            c.extend([if desc.contains("/Entity;") {
                LocalGet(args)
            } else {
                NULL
            }]);
            field(id, 2, 0, c);
            filters::property_copy(id, args + 1, l, c)?;
            c.push(new(CALL, l));
            return Ok(vec![PAYLOAD; 2]);
        }
        "method" | "get" | "delete" | "head" | "options" | "trace" | "put" | "post" => {
            c.push(LocalGet(0));
            dispatch(name, desc, false, l, c)?;
        }
        "async" | "rx" => return asynchronous::invoker(name, desc, id, l, c),
        _ => throw(Builtin::UnsupportedOperationException, l, c),
    }
    Ok(vec![])
}

// The builder is already on the stack. Snapshot it before scheduling.
pub(super) fn dispatch<R: Read + Seek>(
    name: &str,
    desc: &str,
    deferred: bool,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    if name == "method" {
        c.push(LocalGet(1));
    } else {
        c.push(literal(&name.to_ascii_uppercase(), l));
    }
    let build = if desc.contains("/Entity;") {
        c.push(LocalGet(if name == "method" { 2 } else { 1 }));
        "(Ljava/lang/String;Ljakarta/ws/rs/client/Entity;)Ljakarta/ws/rs/client/Invocation;"
    } else {
        "(Ljava/lang/String;)Ljakarta/ws/rs/client/Invocation;"
    };
    c.push(v(REQUEST, "build", build, l)?);
    let ty = if desc.contains("GenericType;") {
        "Ljakarta/ws/rs/core/GenericType;"
    } else if desc.contains("Ljava/lang/Class;") {
        "Ljava/lang/Class;"
    } else if desc.contains("/InvocationCallback;") {
        "Ljakarta/ws/rs/client/InvocationCallback;"
    } else {
        ""
    };
    if !ty.is_empty() {
        c.push(LocalGet(
            desc.split(')').next().unwrap().matches(';').count() as u32,
        ));
    }
    let (op, result) = if deferred {
        ("submit", "Ljava/util/concurrent/Future;")
    } else if ty.is_empty() {
        ("invoke", "Ljakarta/ws/rs/core/Response;")
    } else {
        ("invoke", "Ljava/lang/Object;")
    };
    c.push(v(INVOCATION, op, &format!("({ty}){result}"), l)?);
    Ok(())
}
