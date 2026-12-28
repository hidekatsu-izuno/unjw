use super::*;

pub(super) fn emit<R: Read + Seek>(
    m: Method,
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    match m.name {
        "<init>" => {
            if matches!(m.owner, AccessibleRole | AccessibleState) {
                set(class, 0, 1, c)
            }
        }
        "getContents" => {
            let row = l.classes.load(TARGETS)?;
            let table = l.classes.load("[[Ljava/lang/Object;")?;
            for &(key, value) in api::LEGACY {
                c.extend([
                    W::Call(concat::word(key, l)),
                    W::Call(concat::word(value, l)),
                    W::ArrayNewFixed {
                        array_type_index: row,
                        array_size: 2,
                    },
                ])
            }
            c.push(W::ArrayNewFixed {
                array_type_index: table,
                array_size: api::LEGACY.len() as u32,
            })
        }
        "toString" => c.extend([W::LocalGet(0), call(BUNDLE, "toDisplayString", TEXT, l)?]),
        "toDisplayString" if m.desc == TEXT => c.extend([
            W::LocalGet(0),
            W::Call(static_call(
                class,
                contract("java/util/Locale"),
                "getDefault",
                "()Ljava/util/Locale;",
                l,
            )?),
            call(
                BUNDLE,
                "toDisplayString",
                "(Ljava/util/Locale;)Ljava/lang/String;",
                l,
            )?,
        ]),
        "toDisplayString" => {
            let local = if m.desc.starts_with("(Ljava/util") {
                1
            } else {
                2
            };
            if local == 2 {
                nonnull(1, l, c);
                c.extend([
                    W::LocalGet(1),
                    W::Call(concat::word(
                        "com.sun.accessibility.internal.resources.accessibility",
                        l,
                    )),
                    call(Builtin::String, "equals", "(Ljava/lang/Object;)Z", l)?,
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                ]);
                // A custom bundle belongs to the subclass, which may have
                // a different loader from the platform AccessibleBundle.
                let resource = contract("java/util/ResourceBundle");
                super::super::exceptions::open_catch(c);
                c.extend([
                    W::LocalGet(0),
                    W::Call(l.object_class_function()),
                    call(
                        Builtin::Class,
                        "getClassLoader",
                        "()Ljava/lang/ClassLoader;",
                        l,
                    )?,
                    W::LocalTee(4),
                    W::RefIsNull,
                    W::If(BlockType::Empty),
                    W::Call(static_call(
                        class,
                        Builtin::ClassLoader,
                        "getSystemClassLoader",
                        "()Ljava/lang/ClassLoader;",
                        l,
                    )?),
                    W::LocalSet(4),
                    W::End,
                    W::LocalGet(1),
                    W::LocalGet(2),
                    W::LocalGet(4),
                    W::Call(static_call(
                        class,
                        resource,
                        "getBundle",
                        "(Ljava/lang/String;Ljava/util/Locale;Ljava/lang/ClassLoader;)Ljava/util/ResourceBundle;",
                        l,
                    )?),
                ]);
                field(class, 0, 0, c);
                c.extend([
                    call(
                        resource,
                        "getString",
                        "(Ljava/lang/String;)Ljava/lang/String;",
                        l,
                    )?,
                    W::Return,
                ]);
                super::super::exceptions::close_catch(c);
                c.push(W::LocalSet(4));
                for error in [
                    Builtin::ClassCastException,
                    Builtin::MissingResourceException,
                ] {
                    let target = l.classes.load_builtin(error);
                    c.push(W::LocalGet(4));
                    l.type_test(target, c);
                    c.push(W::If(BlockType::Empty));
                    field(class, 0, 0, c);
                    c.extend([W::Return, W::End]);
                }
                c.extend([
                    W::LocalGet(4),
                    W::Throw(super::super::exceptions::TAG),
                    W::End,
                ])
            }
            nonnull(local, l, c);
            c.extend([
                W::LocalGet(local),
                call(contract("java/util/Locale"), "getLanguage", TEXT, l)?,
                W::Call(concat::word("ja", l)),
                call(Builtin::String, "equals", "(Ljava/lang/Object;)Z", l)?,
                W::LocalSet(local + 1),
            ]);
            field(class, 0, 0, c);
            c.push(W::LocalSet(local + 2));
            nonnull(local + 2, l, c);
            let eq = call(Builtin::String, "equals", "(Ljava/lang/Object;)Z", l)?;
            for &(_, key, en, ja) in api::KEYS {
                if key == en && key == ja {
                    continue;
                }
                c.extend([
                    W::LocalGet(local + 2),
                    W::Call(concat::word(key, l)),
                    eq.clone(),
                    W::If(BlockType::Empty),
                    W::LocalGet(local + 1),
                    W::If(BlockType::Result(PAYLOAD)),
                    W::Call(concat::word(ja, l)),
                    W::Else,
                    W::Call(concat::word(en, l)),
                    W::End,
                    W::Return,
                    W::End,
                ])
            }
            c.push(W::LocalGet(local + 2));
            return Ok(vec![INT, PAYLOAD]);
        }
        _ => unreachable!(),
    }
    Ok(vec![])
}
