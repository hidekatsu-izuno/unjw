use super::*;
use unjw_swing::controls::toolbar::ROLLOVER;
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut locals = vec![];
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    macro_rules! field_at {
        ($t:expr,$i:expr,$key:expr,$d:expr) => {
            field(
                l.classes.load($t)?,
                read_slot(l, class, m, $t, $key, $d)?,
                $i,
                &mut c,
            )
        };
    }
    macro_rules! get {
        ($key:expr,$d:expr) => {
            field_at!(n, 0, $key, $d)
        };
    }
    macro_rules! put {
        ($key:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, n, $key, $d)?),
            ])
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! toolbar {
        () => {
            field_at!(BASIC, 0, "toolBar", tb::BAR)
        };
    }
    if k == "<init>" {
        if matches!(n, tb::MC | tb::MP) {
            let base = if n == tb::MC { tb::CONTAINER } else { tb::PROP };
            let ty = l.classes.load(base)?;
            let init = l
                .construct(class, &method(base, k, tb::ctor(base)), ty, class)?
                .context("toolbar listener")?;
            c.extend([LocalGet(0), LocalGet(1), Call(init)]);
        } else {
            put!("owner", tb::OWNER, LocalGet(1));
        }
    } else if k.starts_with("create") {
        if n == METAL {
            if k == "createDockingListener" {
                locals.push(PAYLOAD);
                let ty = l.allocate(class, tb::MD)?;
                let init = l
                    .construct(class, &method(tb::MD, "<init>", tb::ctor(tb::MD)), ty, ty)?
                    .context("Metal docking listener")?;
                c.extend([l.new_object(ty), LocalTee(1), LocalGet(0)]);
                toolbar!();
                c.extend([Call(init), LocalGet(1)]);
            } else {
                c.push(RefNull(NULL_REF));
            }
        } else {
            locals.push(PAYLOAD);
            let ty = l.allocate(class, tb::HANDLER)?;
            let init = l
                .construct(
                    class,
                    &method(tb::HANDLER, "<init>", tb::ctor(tb::HANDLER)),
                    ty,
                    ty,
                )?
                .context("toolbar handler")?;
            get!("handler", tb::HANDLER_TYPE);
            c.extend([
                LocalTee(1),
                RefIsNull,
                If(E),
                l.new_object(ty),
                LocalTee(1),
                LocalGet(0),
                Call(init),
            ]);
            put!("handler", tb::HANDLER_TYPE, LocalGet(1));
            c.push(End);
            if k == "createDockingListener" {
                c.extend([LocalGet(1), cast(ty)]);
                toolbar!();
                c.push(store(
                    ty,
                    slot(l, class, m, tb::HANDLER, "toolBar", tb::BAR)?,
                ));
            }
            c.push(LocalGet(1));
        }
    } else if matches!(k, "installListeners" | "uninstallListeners") {
        let add = k == "installListeners";
        let action = if add { "add" } else { "remove" };
        locals.extend([PAYLOAD, I]);
        if n == METAL {
            c.extend([
                LocalGet(0),
                Call(l.special_call(class, &method(BASIC, k, "()V"), false)?.0),
            ]);
        }
        for (i, &(key, factory, d)) in tb::LISTENERS.iter().enumerate() {
            if (i < 4) != (n == BASIC) {
                continue;
            }
            if add || i == 5 {
                c.extend([
                    LocalGet(0),
                    cast(class),
                    LocalGet(0),
                    call!(n, factory, &format!("(){d}")),
                    store(class, slot(l, class, m, n, key, d)?),
                ]);
            }
            get!(key, d);
            c.extend([LocalTee(1), RefIsNull, I32Eqz, If(E)]);
            if i == 3 {
                c.extend([I32Const(0), LocalSet(2), Block(E), Loop(E), LocalGet(2)]);
                toolbar!();
                c.extend([call!(CT, "getComponentCount", "()I"), I32GeU, BrIf(1)]);
                toolbar!();
                c.extend([
                    LocalGet(2),
                    call!(CT, "getComponent", "(I)Ljava/awt/Component;"),
                    LocalGet(1),
                    call!(
                        AWT,
                        &format!("{action}FocusListener"),
                        "(Ljava/awt/event/FocusListener;)V"
                    ),
                    LocalGet(2),
                    I32Const(1),
                    I32Add,
                    LocalSet(2),
                    Br(0),
                    End,
                    End,
                ]);
            } else if i == 0 {
                for kind in ["MouseMotion", "Mouse"] {
                    toolbar!();
                    c.extend([
                        LocalGet(1),
                        call!(
                            AWT,
                            &format!("{action}{kind}Listener"),
                            &format!("(Ljava/awt/event/{kind}Listener;)V")
                        ),
                    ]);
                }
            } else {
                let (owner, kind) = if matches!(i, 1 | 5) {
                    (AWT, "PropertyChange")
                } else {
                    (CT, "Container")
                };
                toolbar!();
                c.extend([
                    LocalGet(1),
                    call!(
                        owner,
                        &format!("{action}{kind}Listener"),
                        &format!("({d})V")
                    ),
                ]);
            }
            if !add && n == BASIC {
                put!(key, d, RefNull(NULL_REF));
            }
            c.push(End);
        }
        if !add && n == BASIC {
            put!("handler", tb::HANDLER_TYPE, RefNull(NULL_REF));
        }
    } else if k.starts_with("mouse") {
        return super::docking::bind(l, class, m, c);
    } else {
        locals.extend([PAYLOAD, PAYLOAD, PAYLOAD]);
        get!("owner", tb::OWNER);
        c.push(LocalSet(2));
        field_at!(BASIC, 2, "toolBar", tb::BAR);
        c.push(LocalSet(3));
        match k {
            "componentAdded" | "componentRemoved" => {
                let add = k == "componentAdded";
                c.extend([
                    LocalGet(1),
                    call!(
                        "java/awt/event/ContainerEvent",
                        "getChild",
                        "()Ljava/awt/Component;"
                    ),
                    LocalSet(4),
                ]);
                let (key, _, d) = tb::LISTENERS[3];
                field_at!(BASIC, 2, key, d);
                c.extend([RefIsNull, I32Eqz, If(E), LocalGet(4)]);
                field_at!(BASIC, 2, key, d);
                c.extend([
                    call!(
                        AWT,
                        if add {
                            "addFocusListener"
                        } else {
                            "removeFocusListener"
                        },
                        "(Ljava/awt/event/FocusListener;)V"
                    ),
                    End,
                ]);
                if add {
                    c.extend([
                        LocalGet(2),
                        call!(BASIC, "isRolloverBorders", "()Z"),
                        If(E),
                        LocalGet(2),
                        LocalGet(4),
                        call!(BASIC, "setBorderToRollover", tb::COMP),
                        Else,
                        LocalGet(2),
                        LocalGet(4),
                        call!(BASIC, "setBorderToNonRollover", tb::COMP),
                        End,
                    ]);
                } else {
                    c.extend([
                        LocalGet(2),
                        LocalGet(4),
                        call!(BASIC, "setBorderToNormal", tb::COMP),
                    ]);
                }
            }
            "focusGained" => {
                let base = l.classes.load(BASIC)?;
                c.extend([
                    LocalGet(2),
                    cast(base),
                    LocalGet(3),
                    LocalGet(1),
                    call!(
                        "java/awt/event/ComponentEvent",
                        "getComponent",
                        "()Ljava/awt/Component;"
                    ),
                    call!(BAR, "getComponentIndex", "(Ljava/awt/Component;)I"),
                    store(base, slot(l, class, m, BASIC, "focusedCompIndex", "I")?),
                ]);
            }
            "focusLost" => {}
            "propertyChange" => {
                // JToolBar.setOrientation already adjusts all separator dimensions.
                let event = "java/beans/PropertyChangeEvent";
                c.extend([
                    LocalGet(1),
                    call!(event, "getPropertyName", ui::PREFIX),
                    LocalSet(4),
                    lit!("lookAndFeel"),
                    LocalGet(4),
                    call!(STR, "equals", "(Ljava/lang/Object;)Z"),
                    If(E),
                    LocalGet(3),
                    call!(BAR, "updateUI", "()V"),
                    End,
                    lit!(ROLLOVER),
                    LocalGet(4),
                    call!(STR, "equals", "(Ljava/lang/Object;)Z"),
                    If(E),
                    LocalGet(2),
                    LocalGet(3),
                    call!(BASIC, "installNormalBorders", ui::UI_ARG),
                    LocalGet(2),
                    LocalGet(1),
                    call!(event, "getNewValue", "()Ljava/lang/Object;"),
                    call!(BOOL, "booleanValue", "()Z"),
                    call!(BASIC, "setRolloverBorders", "(Z)V"),
                    End,
                ]);
            }
            _ => bail!("unknown toolbar listener method {m:?}"),
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
