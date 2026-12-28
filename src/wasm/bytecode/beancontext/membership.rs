use super::*;
const CREATE_CHILD: &str =
    "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/beans/beancontext/BeanContextSupport$BCSChild;";
const MEMBER_EVT: &str = "(Ljava/beans/beancontext/BeanContextMembershipEvent;)V";
const AFFILIATE: &str = "(Ljava/beans/beancontext/BeanContext;)V";
pub(super) fn emit<R: Read + Seek>(
    m: Method,
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let Method(_, n, d, _) = m;
    match n {
        "<init>" => {
            let args = (d.matches(';').count() + d.matches('Z').count()) as u32;
            let tmp = args + 1;
            let (_, init) = collections::constructor(
                class,
                bean(ChildSupport),
                "(Ljava/beans/beancontext/BeanContextChild;)V",
                l,
            )?;
            c.extend([
                W::LocalGet(0),
                if args > 0 { W::LocalGet(1) } else { NIL },
                W::Call(init),
            ]);
            if args >= 2 {
                set(class, LOCALE, W::LocalGet(2), c)
            }
            field(class, LOCALE, 0, c);
            c.extend([W::RefIsNull, W::If(BlockType::Empty)]);
            set(
                class,
                LOCALE,
                W::Call(static_call(
                    class,
                    contract("java/util/Locale"),
                    "getDefault",
                    "()Ljava/util/Locale;",
                    l,
                )?),
                c,
            );
            c.push(W::End);
            set(
                class,
                DESIGN,
                if args >= 3 {
                    W::LocalGet(3)
                } else {
                    W::I32Const(0)
                },
                c,
            );
            set(
                class,
                GUI,
                if args >= 4 {
                    W::LocalGet(4)
                } else {
                    W::I32Const(1)
                },
                c,
            );
            init_slot(
                class,
                CHILDREN,
                Builtin::Collections(Coll::HashMap),
                tmp,
                l,
                c,
            )?;
            init_slot(class, MEMBERS, LIST, tmp, l, c)?;
            c.extend([W::LocalGet(0), call(bean(Support), "initialize", "()V", l)?]);
            return Ok(vec![PAYLOAD]);
        }
        "getBeanContextPeer" => field(class, 0, 0, c),
        "getLocale" => field(class, LOCALE, 0, c),
        "setLocale" => {
            c.extend([
                W::LocalGet(1),
                W::RefIsNull,
                W::If(BlockType::Empty),
                W::Return,
                W::End,
            ]);
            field(class, LOCALE, 0, c);
            c.push(W::LocalSet(2));
            for fire in ["fireVetoableChange", "firePropertyChange"] {
                c.extend([
                    W::LocalGet(0),
                    literal("locale", l),
                    W::LocalGet(2),
                    W::LocalGet(1),
                    call(bean(ChildSupport), fire, child::CHANGE, l)?,
                ]);
                if fire == "fireVetoableChange" {
                    set(class, LOCALE, W::LocalGet(1), c)
                }
            }
            return Ok(vec![PAYLOAD]);
        }
        "isDesignTime" => field(class, DESIGN, 0, c),
        "setDesignTime" => {
            field(class, DESIGN, 0, c);
            c.extend([W::LocalGet(1), W::I32Ne, W::If(BlockType::Empty)]);
            set(class, DESIGN, W::LocalGet(1), c);
            field(class, 1, 0, c);
            c.extend([
                literal("designTime", l),
                W::LocalGet(1),
                W::I32Eqz,
                W::LocalGet(1),
                call(
                    contract("java/beans/PropertyChangeSupport"),
                    "firePropertyChange",
                    "(Ljava/lang/String;ZZ)V",
                    l,
                )?,
                W::End,
            ]);
        }
        "dontUseGui" | "okToUseGui" => set(class, GUI, W::I32Const((n == "okToUseGui") as i32), c),
        "isSerializing" | "needsGui" | "avoidingGui" => c.push(W::I32Const(0)),
        "size" | "isEmpty" | "contains" | "containsKey" => {
            field(class, CHILDREN, 0, c);
            if n.starts_with("contains") {
                c.push(W::LocalGet(1))
            }
            c.push(call(
                MAP,
                if n == "contains" { "containsKey" } else { n },
                d,
                l,
            )?)
        }
        "iterator" | "bcsChildren" | "toArray" | "copyChildren" | "containsAll" => {
            field(class, CHILDREN, 0, c);
            c.push(if n == "bcsChildren" {
                call(MAP, "values", "()Ljava/util/Collection;", l)?
            } else {
                call(MAP, "keySet", "()Ljava/util/Set;", l)?
            });
            if !d.starts_with("()") {
                c.push(W::LocalGet(1))
            }
            c.push(call(
                COLLECTION,
                match n {
                    "bcsChildren" => "iterator",
                    "copyChildren" => "toArray",
                    _ => n,
                },
                d,
                l,
            )?);
            if n == "iterator" {
                c.push(W::StructNew(ty(BCSIterator, l)));
            }
        }
        "add" | "remove" => return change(class, n == "add", d != HAS, l, c),
        "addAll" | "removeAll" | "retainAll" | "clear" => {
            throw(Builtin::UnsupportedOperationException, l, c)
        }
        "validatePendingAdd" | "validatePendingRemove" => c.push(W::I32Const(1)),
        "addBeanContextMembershipListener" | "removeBeanContextMembershipListener" => {
            listeners(class, MEMBERS, n, l, c)?
        }
        "fireChildrenAdded" | "fireChildrenRemoved" => {
            field(class, MEMBERS, 0, c);
            c.push(W::LocalSet(2));
            for_listener(
                2,
                3,
                bean(MembershipListener),
                if n == "fireChildrenAdded" {
                    "childrenAdded"
                } else {
                    "childrenRemoved"
                },
                MEMBER_EVT,
                1,
                l,
                c,
            )?;
            return Ok(vec![PAYLOAD; 2]);
        }
        "createBCSChild" => c.extend([
            W::LocalGet(1),
            W::LocalGet(2),
            W::StructNew(ty(BCSChild, l)),
        ]),
        "classEquals" => c.extend([W::LocalGet(0), W::LocalGet(1), W::RefEq]),
        "getResource" | "getResourceAsStream" => {
            nonnull(1, l, c);
            nonnull(2, l, c);
            field(class, CHILDREN, 0, c);
            c.extend([W::LocalGet(2), call(MAP, "containsKey", HAS, l)?, W::I32Eqz]);
            reject(Builtin::IllegalArgumentException, l, c);
            c.extend([
                W::LocalGet(2),
                W::Call(l.object_class_function()),
                call(
                    Builtin::Class,
                    "getClassLoader",
                    "()Ljava/lang/ClassLoader;",
                    l,
                )?,
                W::LocalTee(3),
                W::RefIsNull,
                W::If(BlockType::Empty),
                W::Call(static_call(
                    class,
                    Builtin::ClassLoader,
                    "getSystemClassLoader",
                    "()Ljava/lang/ClassLoader;",
                    l,
                )?),
                W::LocalSet(3),
                W::End,
                W::LocalGet(3),
                W::LocalGet(1),
                call(
                    Builtin::ClassLoader,
                    n,
                    if n == "getResource" {
                        "(Ljava/lang/String;)Ljava/net/URL;"
                    } else {
                        "(Ljava/lang/String;)Ljava/io/InputStream;"
                    },
                    l,
                )?,
            ]);
            return Ok(vec![PAYLOAD]);
        }
        "instantiateChild" => {
            c.extend([
                W::LocalGet(1),
                W::I32Const(1),
                W::Call(static_call(
                    class,
                    Builtin::ClassLoader,
                    "getSystemClassLoader",
                    "()Ljava/lang/ClassLoader;",
                    l,
                )?),
                W::Call(static_call(
                    class,
                    Builtin::Class,
                    "forName",
                    "(Ljava/lang/String;ZLjava/lang/ClassLoader;)Ljava/lang/Class;",
                    l,
                )?),
                call(Builtin::Class, "newInstance", "()Ljava/lang/Object;", l)?,
                W::LocalSet(2),
                W::LocalGet(0),
                W::LocalGet(2),
                call(bean(Support), "add", HAS, l)?,
                W::Drop,
                W::LocalGet(2),
            ]);
            return Ok(vec![PAYLOAD]);
        }
        n if n.starts_with("getChild") => {
            let (_, result) = d.split_once(")L").expect("getChild returns an object");
            let t = l
                .classes
                .load(result.strip_suffix(';').expect("reference type"))?;
            c.push(W::LocalGet(0));
            l.type_test(t, c);
            c.extend([
                W::If(BlockType::Result(PAYLOAD)),
                W::LocalGet(0),
                W::Else,
                NIL,
                W::End,
            ])
        }
        "initialize" | "childDeserializedHook" | "childJustAddedHook" | "childJustRemovedHook" => {}
        "propertyChange" | "vetoableChange" => return child_change(class, n, l, c),
        _ => unreachable!("{n}"),
    }
    Ok(vec![])
}
fn change<R: Read + Seek>(
    class: u32,
    add: bool,
    flag: bool,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let tmp = 2 + flag as u32;
    c.extend([W::LocalGet(1), W::RefIsNull]);
    reject(Builtin::IllegalArgumentException, l, c);
    field(class, CHILDREN, 0, c);
    c.extend([W::LocalGet(1), call(MAP, "containsKey", HAS, l)?]);
    if !add {
        c.push(W::I32Eqz)
    }
    c.extend([
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::Return,
        W::End,
        W::LocalGet(0),
        W::LocalGet(1),
        call(
            bean(Support),
            if add {
                "validatePendingAdd"
            } else {
                "validatePendingRemove"
            },
            HAS,
            l,
        )?,
        W::I32Eqz,
    ]);
    reject(Builtin::IllegalStateException, l, c);
    // Keep a symmetric pair of records for a proxy and its actual child.
    // Removing either object must detach the child and remove both entries.
    let partner = tmp + 1;
    let target = tmp + 2;
    let changed = tmp + 3;
    let proxy = l.classes.load_builtin(bean(Proxy));
    let child = l.classes.load_builtin(bean(Child));
    c.extend([W::LocalGet(1), W::LocalSet(target)]);
    if !add {
        field(class, CHILDREN, 0, c);
        c.extend([W::LocalGet(1), call(MAP, "get", GET, l)?, W::LocalSet(tmp)]);
        field(ty(BCSChild, l), 1, tmp, c);
        c.push(W::LocalSet(partner));
    }
    c.push(W::LocalGet(1));
    l.type_test(proxy, c);
    c.push(W::If(BlockType::Empty));
    if add {
        c.push(W::LocalGet(1));
        l.type_test(child, c);
        reject(Builtin::IllegalArgumentException, l, c);
        c.extend([
            W::LocalGet(1),
            call(
                bean(Proxy),
                "getBeanContextProxy",
                "()Ljava/beans/beancontext/BeanContextChild;",
                l,
            )?,
            W::LocalSet(partner),
        ]);
        nonnull(partner, l, c);
    }
    c.extend([W::LocalGet(partner), W::LocalSet(target), W::End]);
    // The child can request a parent service during setBeanContext. Register
    // both halves before the callback, but defer membership notifications.
    let previous = tmp + 4;
    if add {
        for (obj, other, record) in [(1, partner, tmp), (partner, 1, changed)] {
            if obj == partner {
                c.extend([
                    W::LocalGet(partner),
                    W::RefIsNull,
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                ]);
            }
            c.extend([
                W::LocalGet(0),
                W::LocalGet(obj),
                W::LocalGet(other),
                call(bean(Support), "createBCSChild", CREATE_CHILD, l)?,
                W::LocalSet(record),
            ]);
            if obj == partner {
                c.push(W::End);
            }
        }
        field(class, CHILDREN, 0, c);
        c.extend([
            W::LocalGet(1),
            W::LocalGet(tmp),
            call(MAP, "put", PUT, l)?,
            W::Drop,
            W::LocalGet(partner),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
        ]);
        field(class, CHILDREN, 0, c);
        c.extend([
            W::LocalGet(partner),
            W::LocalGet(changed),
            call(MAP, "put", PUT, l)?,
            W::LocalSet(previous),
            W::End,
        ]);
    }
    c.push(W::LocalGet(target));
    l.type_test(child, c);
    c.push(W::If(BlockType::Empty));
    if !add {
        watch(target, false, l, c)?;
    }
    if flag {
        c.extend([W::LocalGet(2), W::If(BlockType::Empty)])
    }
    c.push(W::Block(BlockType::Empty));
    exceptions::open_catch(c);
    c.push(W::LocalGet(target));
    if add {
        field(class, PEER, 0, c)
    } else {
        c.push(NIL)
    }
    c.extend([call(bean(Child), "setBeanContext", AFFILIATE, l)?, W::Br(2)]);
    exceptions::close_catch(c);
    c.push(W::LocalSet(tmp));
    if add {
        field(class, CHILDREN, 0, c);
        c.extend([
            W::LocalGet(1),
            call(MAP, "remove", GET, l)?,
            W::Drop,
            W::LocalGet(partner),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::LocalGet(previous),
            W::RefIsNull,
            W::If(BlockType::Empty),
        ]);
        field(class, CHILDREN, 0, c);
        c.extend([
            W::LocalGet(partner),
            call(MAP, "remove", GET, l)?,
            W::Drop,
            W::Else,
        ]);
        field(class, CHILDREN, 0, c);
        c.extend([
            W::LocalGet(partner),
            W::LocalGet(previous),
            call(MAP, "put", PUT, l)?,
            W::Drop,
            W::End,
            W::End,
        ]);
    } else {
        watch(target, true, l, c)?;
    }
    c.push(W::LocalGet(tmp));
    let veto = l
        .classes
        .load_builtin(contract("java/beans/PropertyVetoException"));
    l.type_test(veto, c);
    reject(Builtin::IllegalStateException, l, c);
    c.extend([W::LocalGet(tmp), W::Throw(exceptions::TAG), W::End]);
    if flag {
        c.push(W::End)
    }
    if add {
        watch(target, true, l, c)?;
    }
    c.push(W::End);
    let (list, init) = collections::constructor(class, LIST, "()V", l)?;
    c.extend([
        W::StructNewDefault(list),
        W::LocalTee(changed),
        W::Call(init),
    ]);
    for obj in [1, partner] {
        if obj == partner {
            c.extend([
                W::LocalGet(partner),
                W::RefIsNull,
                W::I32Eqz,
                W::If(BlockType::Empty),
            ])
        }
        field(class, CHILDREN, 0, c);
        c.push(W::LocalGet(obj));
        c.extend([
            call(MAP, if add { "get" } else { "remove" }, GET, l)?,
            W::LocalSet(tmp),
        ]);
        c.extend([
            W::LocalGet(0),
            W::LocalGet(obj),
            W::LocalGet(tmp),
            call(
                bean(Support),
                if add {
                    "childJustAddedHook"
                } else {
                    "childJustRemovedHook"
                },
                "(Ljava/lang/Object;Ljava/beans/beancontext/BeanContextSupport$BCSChild;)V",
                l,
            )?,
            W::LocalGet(changed),
            W::LocalGet(obj),
            call(LIST, "add", HAS, l)?,
            W::Drop,
        ]);
        if obj == partner {
            c.push(W::End)
        }
    }
    c.push(W::LocalGet(0));
    field(class, PEER, 0, c);
    c.extend([
        NIL,
        W::LocalGet(changed),
        W::StructNew(ty(MembershipEvent, l)),
        call(
            bean(Support),
            if add {
                "fireChildrenAdded"
            } else {
                "fireChildrenRemoved"
            },
            MEMBER_EVT,
            l,
        )?,
        W::I32Const(1),
    ]);
    Ok(vec![PAYLOAD; 4 + usize::from(add)])
}

// A child may transfer to another context directly. Listen to its bound and
// constrained beanContext property so both contexts observe the same membership.
fn watch<R: Read + Seek>(
    target: u32,
    enable: bool,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    for (add, remove, desc) in [
        (
            "addPropertyChangeListener",
            "removePropertyChangeListener",
            "(Ljava/lang/String;Ljava/beans/PropertyChangeListener;)V",
        ),
        (
            "addVetoableChangeListener",
            "removeVetoableChangeListener",
            "(Ljava/lang/String;Ljava/beans/VetoableChangeListener;)V",
        ),
    ] {
        c.extend([
            W::LocalGet(target),
            literal("beanContext", l),
            W::LocalGet(0),
            call(bean(Child), if enable { add } else { remove }, desc, l)?,
        ]);
    }
    Ok(())
}
fn child_change<R: Read + Seek>(
    class: u32,
    n: &str,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let event = contract("java/beans/PropertyChangeEvent");
    c.extend([
        W::Block(BlockType::Empty),
        literal("beanContext", l),
        W::LocalGet(1),
        call(event, "getPropertyName", "()Ljava/lang/String;", l)?,
        W::Call(l.string_equals()),
        W::I32Eqz,
        W::BrIf(0),
    ]);
    field(class, CHILDREN, 0, c);
    c.extend([
        W::LocalGet(1),
        call(
            contract("java/util/EventObject"),
            "getSource",
            "()Ljava/lang/Object;",
            l,
        )?,
        W::LocalTee(2),
        call(MAP, "containsKey", HAS, l)?,
        W::I32Eqz,
        W::BrIf(0),
    ]);
    field(class, PEER, 0, c);
    c.extend([
        W::LocalGet(1),
        call(event, "getNewValue", "()Ljava/lang/Object;", l)?,
        W::RefEq,
        W::BrIf(0),
    ]);
    if n == "propertyChange" {
        field(class, PEER, 0, c);
        c.extend([
            W::LocalGet(1),
            call(event, "getOldValue", "()Ljava/lang/Object;", l)?,
            W::RefEq,
            W::I32Eqz,
            W::BrIf(0),
            W::LocalGet(0),
            W::LocalGet(2),
            W::I32Const(0),
            call(bean(Support), "remove", "(Ljava/lang/Object;Z)Z", l)?,
            W::Drop,
        ])
    } else {
        let (t, init) = collections::constructor(
            class,
            contract("java/beans/PropertyVetoException"),
            "(Ljava/lang/String;Ljava/beans/PropertyChangeEvent;)V",
            l,
        )?;
        c.extend([
            W::LocalGet(0),
            W::LocalGet(2),
            call(bean(Support), "validatePendingRemove", HAS, l)?,
            W::BrIf(0),
            W::StructNewDefault(t),
            W::LocalTee(2),
            literal("current BeanContext vetoes setBeanContext()", l),
            W::LocalGet(1),
            W::Call(init),
            W::LocalGet(2),
            W::Throw(exceptions::TAG),
        ])
    }
    c.push(W::End);
    Ok(vec![PAYLOAD])
}
