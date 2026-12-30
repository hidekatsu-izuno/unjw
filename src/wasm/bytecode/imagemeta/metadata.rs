use super::*;
const CONTROL: &str = "()Ljavax/imageio/metadata/IIOMetadataController;";
const RESULT: &str = "()Ljavax/imageio/metadata/IIOMetadataFormat;";
const M: Builtin = B(Metadata);
const STRINGS: &str = "[Ljava/lang/String;";
fn copy(a: u32, local: u32, c: &mut Code) {
    c.extend([
        W::LocalGet(local),
        cast(a),
        W::ArrayLen,
        W::ArrayNewDefault(a),
        W::LocalTee(local + 1),
        cast(a),
        W::I32Const(0),
        W::LocalGet(local),
        cast(a),
        W::I32Const(0),
        W::LocalGet(local),
        cast(a),
        W::ArrayLen,
        W::ArrayCopy {
            array_type_index_dst: a,
            array_type_index_src: a,
        },
        W::LocalGet(local + 1),
    ]);
}
pub(super) fn emit<T: Read + Seek>(
    m: Method,
    class: u32,
    l: &mut Linker<T>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let Method(owner, name, desc, _) = m;
    match name {
        "<init>" if owner == InvalidTree => {
            let cause = desc.contains("Throwable;");
            let base = InvalidTree.parent();
            let parent = l.classes.load_builtin(base);
            let sig = if cause {
                "(Ljava/lang/String;Ljava/lang/Throwable;)V"
            } else {
                "(Ljava/lang/String;)V"
            };
            let init = l
                .construct(
                    class,
                    &MethodRef {
                        class: base.name().into(),
                        name: name.into(),
                        descriptor: sig.into(),
                    },
                    parent,
                    class,
                )?
                .unwrap();
            c.extend([W::LocalGet(0), W::LocalGet(1)]);
            if cause {
                c.push(W::LocalGet(2))
            }
            c.push(W::Call(init));
            set(class, 5, W::LocalGet(if cause { 3 } else { 2 }), c)
        }
        "getOffendingNode" => get(class, 5, c),
        "<init>" if desc == "()V" => {}
        "<init>" => {
            let arr = l.classes.load(STRINGS)?;
            for i in 0..3 {
                set(class, i, W::LocalGet(i + 1), c)
            }
            c.extend([
                W::LocalGet(4),
                W::RefIsNull,
                W::If(E),
                W::LocalGet(5),
                W::RefIsNull,
                W::I32Eqz,
            ]);
            check(
                "extraMetadataFormatNames == null && extraMetadataFormatClassNames != null!",
                l,
                c,
            );
            c.extend([W::Else, W::LocalGet(4), cast(arr), W::ArrayLen, W::I32Eqz]);
            check("extraMetadataFormatNames.length == 0!", l, c);
            c.extend([W::LocalGet(5), W::RefIsNull]);
            check(
                "extraMetadataFormatNames != null && extraMetadataFormatClassNames == null!",
                l,
                c,
            );
            c.extend([
                W::LocalGet(4),
                cast(arr),
                W::ArrayLen,
                W::LocalGet(5),
                cast(arr),
                W::ArrayLen,
                W::I32Ne,
            ]);
            check(
                "extraMetadataFormatClassNames.length != extraMetadataFormatNames.length!",
                l,
                c,
            );
            for i in [3, 4] {
                c.extend([
                    W::LocalGet(0),
                    cast(class),
                    W::LocalGet(i + 1),
                    W::LocalSet(6),
                ]);
                copy(arr, 6, c);
                c.push(write(class, i))
            }
            c.push(W::End);
            return Ok(vec![R, R]);
        }
        "isStandardMetadataFormatSupported" => get(class, 0, c),
        "getNativeMetadataFormatName" => get(class, 1, c),
        "getExtraMetadataFormatNames" => {
            let arr = l.classes.load(STRINGS)?;
            get(class, 3, c);
            c.extend([W::LocalTee(1), W::RefIsNull, W::If(BR), NIL, W::Else]);
            copy(arr, 1, c);
            c.push(W::End);
            return Ok(vec![R, R]);
        }
        "getMetadataFormatNames" => {
            let a = l.classes.load(STRINGS)?;
            create(class, LIST, 1, l, c)?;
            c.extend([
                W::LocalGet(0),
                call(M, "getNativeMetadataFormatName", TEXT, l)?,
                W::LocalTee(2),
                W::RefIsNull,
                W::I32Eqz,
                W::If(E),
                W::LocalGet(1),
                W::LocalGet(2),
                call(LIST, "add", ADD, l)?,
                W::Drop,
                W::End,
                W::LocalGet(0),
                call(M, "isStandardMetadataFormatSupported", "()Z", l)?,
                W::If(E),
                W::LocalGet(1),
                lit(STD, l),
                call(LIST, "add", ADD, l)?,
                W::Drop,
                W::End,
                W::LocalGet(0),
                call(M, "getExtraMetadataFormatNames", "()[Ljava/lang/String;", l)?,
                W::LocalTee(2),
                W::RefIsNull,
                W::I32Eqz,
                W::If(E),
                W::Block(E),
                W::Loop(E),
                W::LocalGet(3),
                W::LocalGet(2),
                cast(a),
                W::ArrayLen,
                W::I32GeU,
                W::BrIf(1),
                W::LocalGet(1),
                W::LocalGet(2),
                cast(a),
                W::LocalGet(3),
                W::ArrayGet(a),
                call(LIST, "add", ADD, l)?,
                W::Drop,
            ]);
            next(3, c);
            c.extend([
                W::End,
                W::LocalGet(1),
                call(LIST, "size", SIZE, l)?,
                W::If(BR),
                W::LocalGet(1),
            ]);
            to_strings(l, c)?;
            c.extend([W::Else, NIL, W::End]);
            return Ok(vec![R, R, I]);
        }
        "getMetadataFormat" => return resolve(class, l, c),
        "getStandardTree" => {
            let (node, init) =
                collections::constructor(class, B(Node), "(Ljava/lang/String;)V", l)?;
            c.extend([
                W::StructNewDefault(node),
                W::LocalTee(1),
                lit(STD, l),
                W::Call(init),
            ]);
            for hook in [
                "Chroma",
                "Compression",
                "Data",
                "Dimension",
                "Document",
                "Text",
                "Tile",
                "Transparency",
            ] {
                // These subclass hooks are protected. The caller must be IIOMetadata.
                let method = MethodRef {
                    class: M.name().into(),
                    name: format!("getStandard{hook}Node"),
                    descriptor: desc.into(),
                };
                let invoke = l.virtual_call(class, &method, false)?.0;
                c.extend([
                    W::LocalGet(0),
                    W::Call(invoke),
                    W::LocalTee(2),
                    W::RefIsNull,
                    W::I32Eqz,
                    W::If(E),
                    W::LocalGet(1),
                    W::LocalGet(2),
                    call(
                        B(Node),
                        "appendChild",
                        "(Lorg/w3c/dom/Node;)Lorg/w3c/dom/Node;",
                        l,
                    )?,
                    W::Drop,
                    W::End,
                ]);
            }
            c.push(W::LocalGet(1));
            return Ok(vec![R, R]);
        }
        "setFromTree" => c.extend([
            W::LocalGet(0),
            call(M, "reset", "()V", l)?,
            W::LocalGet(0),
            W::LocalGet(1),
            W::LocalGet(2),
            call(M, "mergeTree", desc, l)?,
        ]),
        "setController" => set(class, 6, W::LocalGet(1), c),
        "getController" => get(class, 6, c),
        "getDefaultController" => get(class, 5, c),
        "hasController" => c.extend([
            W::LocalGet(0),
            call(M, "getController", CONTROL, l)?,
            W::RefIsNull,
            W::I32Eqz,
        ]),
        "activateController" => {
            c.extend([
                W::LocalGet(0),
                call(M, "hasController", "()Z", l)?,
                W::I32Eqz,
                W::If(E),
            ]);
            exceptions::throw_new_with_message(
                l.exception(Builtin::IllegalStateException),
                lit("hasController() == false!", l),
                c,
            );
            c.extend([
                W::End,
                W::LocalGet(0),
                call(M, "getController", CONTROL, l)?,
                W::LocalGet(0),
                call(
                    B(Controller),
                    "activate",
                    "(Ljavax/imageio/metadata/IIOMetadata;)Z",
                    l,
                )?,
            ])
        }
        _ if name.starts_with("getStandard") => c.push(NIL),
        _ => unreachable!(),
    }
    Ok(vec![])
}
fn resolve<T: Read + Seek>(class: u32, l: &mut Linker<T>, c: &mut Code) -> Result<Vec<ValType>> {
    let a = l.classes.load(STRINGS)?;
    c.extend([W::LocalGet(1), W::RefIsNull]);
    check("formatName == null!", l, c);
    get(class, 0, c);
    c.extend([
        W::LocalGet(1),
        lit(STD, l),
        W::Call(l.string_equals()),
        W::I32And,
        W::If(E),
        W::Call(static_call(
            class,
            B(FormatImpl),
            "getStandardFormatInstance",
            RESULT,
            l,
        )?),
        W::Return,
        W::End,
        W::LocalGet(1),
    ]);
    get(class, 1, c);
    c.extend([W::Call(l.string_equals()), W::If(E)]);
    get(class, 2, c);
    c.extend([W::LocalSet(2), W::Else]);
    get(class, 3, c);
    c.extend([
        W::RefIsNull,
        W::I32Eqz,
        W::If(E),
        W::Block(E),
        W::Loop(E),
        W::LocalGet(3),
    ]);
    get(class, 3, c);
    c.extend([cast(a), W::ArrayLen, W::I32GeU, W::BrIf(1), W::LocalGet(1)]);
    get(class, 3, c);
    c.extend([
        cast(a),
        W::LocalGet(3),
        W::ArrayGet(a),
        W::Call(l.string_equals()),
        W::If(E),
    ]);
    get(class, 4, c);
    c.extend([
        cast(a),
        W::LocalGet(3),
        W::ArrayGet(a),
        W::LocalSet(2),
        W::Br(2),
        W::End,
    ]);
    next(3, c);
    c.extend([W::End, W::End, W::LocalGet(2), W::RefIsNull]);
    check("Unsupported format name", l, c);
    c.extend([
        W::LocalGet(2),
        lit("com.sun.imageio.plugins.wbmp.WBMPMetadataFormat", l),
        W::Call(l.string_equals()),
        W::If(E),
        W::Call(static_call(class, B(WbmpFormat), "getInstance", RESULT, l)?),
        W::Return,
        W::End,
    ]);
    // A dynamic Method.invoke here would root every reflective entry point
    // even when the application only asks for the standard format. Resolve
    // the documented public static format factories once per deployment.
    let fmt = l.classes.load_builtin(B(Format));
    let flags = PUBLIC | crate::java::classfile::STATIC;
    exceptions::open_catch(c);
    for name in l.classes.classpath_class_names() {
        let Ok(owner) = l.classes.load(&name) else {
            continue;
        };
        if l.classes.access(owner) & PUBLIC == 0 {
            continue;
        }
        let Some(file) = l.classes.file(owner) else {
            continue;
        };
        for method in &file.methods {
            if method.name != "getInstance" || method.access & flags != flags {
                continue;
            }
            let Some(result) = method
                .descriptor
                .strip_prefix("()L")
                .and_then(|s| s.strip_suffix(';'))
            else {
                continue;
            };
            let Ok(result) = l.classes.load(result) else {
                continue;
            };
            if !l.classes.is_assignable(result, fmt) {
                continue;
            }
            let target = MethodRef {
                class: name.clone(),
                name: method.name.clone(),
                descriptor: method.descriptor.clone(),
            };
            let factory = l.call(class, &target, l.classes.is_interface(owner))?;
            c.extend([
                W::LocalGet(2),
                lit(&name.replace('/', "."), l),
                W::Call(l.string_equals()),
                W::If(E),
                W::Call(l.initialize(owner)),
                W::Call(factory),
                W::Return,
                W::End,
            ]);
        }
    }
    c.extend(exceptions::throw_new(
        l.exception(Builtin::ClassNotFoundException),
    ));
    exceptions::close_catch(c);
    c.push(W::LocalSet(2));
    c.extend(exceptions::new_throwable(
        l.exception(Builtin::IllegalStateException),
        W::LocalGet(2),
        lit("Can't obtain format", l),
        true,
    ));
    c.push(W::Throw(exceptions::TAG));
    Ok(vec![R, I])
}
