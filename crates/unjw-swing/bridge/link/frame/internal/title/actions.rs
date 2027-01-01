use super::*;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let k = m.name.as_str();
    let n = m.class.as_str();
    let mut c = vec![];
    nonnull(0, l, &mut c);
    let mut locals = vec![];
    let title = l.classes.load(t::TITLE)?;
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), $t == ACT)?.0)
        };
    }
    macro_rules! get {
        ($i:expr,$k:expr,$d:expr) => {
            field(title, read_slot(l, class, m, t::TITLE, $k, $d)?, $i, &mut c)
        };
    }
    macro_rules! flag {
        ($k:expr) => {
            c.extend([LocalGet(3), call!(FRAME, $k, "()Z")])
        };
    }
    macro_rules! when {
        ($s:expr) => {
            c.extend([
                Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1),
                LocalGet(3),
                call!("java/lang/String", "equals", "(Ljava/lang/Object;)Z"),
                If(E),
            ])
        };
    }
    match k {
        "<init>" => c.extend([
            LocalGet(0),
            cast(class),
            LocalGet(1),
            store(class, slot(l, class, m, t::POST, "frame", desk::TYPE)?),
        ]),
        "run" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            field(
                class,
                read_slot(l, class, m, t::POST, "frame", desk::TYPE)?,
                0,
                &mut c,
            );
            c.push(LocalSet(1));
            let ty = l.allocate(class, EVENT_CLASS)?;
            let ctor = l
                .construct(class, &method(EVENT_CLASS, "<init>", INIT_EVENT), ty, ty)?
                .context("closing event")?;
            c.extend([
                l.new_object(ty),
                LocalTee(2),
                LocalGet(1),
                I32Const(FIRST + 1),
                Call(ctor),
                LocalGet(1),
                LocalGet(2),
                call!(FRAME, "dispatchEvent", "(Ljava/awt/AWTEvent;)V"),
            ]);
        }
        "postClosingEvent" => {
            locals.push(PAYLOAD);
            let ty = l.allocate(class, t::POST)?;
            let ctor = l
                .construct(class, &method(t::POST, "<init>", desk::ARG), ty, ty)?
                .context("closing event delivery")?;
            c.extend([
                l.new_object(ty),
                LocalTee(2),
                LocalGet(1),
                Call(ctor),
                LocalGet(2),
                Call(l.call(
                    class,
                    &method(
                        "java/awt/EventQueue",
                        "invokeLater",
                        "(Ljava/lang/Runnable;)V",
                    ),
                    false,
                )?),
            ]);
        }
        "enableActions" => {
            locals.extend([PAYLOAD; 3]);
            get!(0, "frame", desk::TYPE);
            c.push(LocalSet(3));
            for (_, name, _, _) in t::ACTIONS {
                get!(0, name, t::ACTION_REF);
                match name {
                    "closeAction" => flag!("isClosable"),
                    "restoreAction" => {
                        flag!("isMaximum");
                        flag!("isIcon");
                        c.push(I32Or);
                    }
                    "maximizeAction" => {
                        flag!("isMaximizable");
                        flag!("isMaximum");
                        c.push(I32Eqz);
                        flag!("isIcon");
                        c.extend([I32Or, I32And]);
                    }
                    "iconifyAction" => {
                        flag!("isIconifiable");
                        flag!("isIcon");
                        c.extend([I32Eqz, I32And]);
                    }
                    _ => c.push(I32Const(0)),
                }
                c.push(call!(ACT, "setEnabled", "(Z)V"));
            }
        }
        "propertyChange" => {
            locals.extend([PAYLOAD; 2]);
            field(
                class,
                read_slot(l, class, m, n, "this$0", t::TYPE)?,
                0,
                &mut c,
            );
            c.extend([
                LocalSet(2),
                LocalGet(1),
                call!(
                    "java/beans/PropertyChangeEvent",
                    "getPropertyName",
                    GET_TEXT
                ),
                LocalSet(3),
            ]);
            when!("selected");
            c.extend([LocalGet(2), call!(COMPONENT, "repaint", "()V"), Return, End]);
            for prop in ["icon", "maximum"] {
                when!(prop);
                c.extend([
                    LocalGet(2),
                    call!(t::TITLE, "setButtonIcons", "()V"),
                    LocalGet(2),
                    call!(t::TITLE, "enableActions", "()V"),
                    Return,
                    End,
                ]);
            }
            for (prop, key) in [
                ("closable", "closeButton"),
                ("maximizable", "maxButton"),
                ("iconable", "iconButton"),
            ] {
                when!(prop);
                c.extend([
                    LocalGet(1),
                    call!("java/beans/PropertyChangeEvent", "getNewValue", GET),
                    call!("java/lang/Boolean", "booleanValue", "()Z"),
                    If(E),
                    LocalGet(2),
                ]);
                get!(2, key, t::BUTTON_REF);
                c.extend([call!(COMPONENT, "add", ADD), Drop, Else, LocalGet(2)]);
                get!(2, key, t::BUTTON_REF);
                c.extend([call!(COMPONENT, "remove", REMOVE), End, End]);
            }
            c.extend([
                LocalGet(2),
                call!(t::TITLE, "enableActions", "()V"),
                LocalGet(2),
                call!(COMPONENT, "revalidate", "()V"),
                LocalGet(2),
                call!(COMPONENT, "repaint", "()V"),
            ]);
        }
        "actionPerformed" => {
            locals.extend([PAYLOAD; 2]);
            field(
                class,
                read_slot(l, class, m, n, "this$0", t::TYPE)?,
                0,
                &mut c,
            );
            c.push(LocalSet(2));
            get!(2, "frame", desk::TYPE);
            c.push(LocalSet(3));
            let command = t::ACTIONS.iter().find(|i| i.0 == n).unwrap().1;
            if command == "closeAction" {
                flag!("isClosable");
                c.extend([
                    If(E),
                    LocalGet(3),
                    call!(FRAME, "doDefaultCloseAction", "()V"),
                    End,
                ]);
            } else if !matches!(command, "sizeAction" | "moveAction") {
                c.extend([
                    Block(BlockType::Result(PAYLOAD)),
                    TryTable(
                        E,
                        std::borrow::Cow::Borrowed(&[wasm_encoder::Catch::One {
                            tag: exceptions::TAG,
                            label: 0,
                        }]),
                    ),
                ]);
                if command == "iconifyAction" {
                    flag!("isIconifiable");
                    c.extend([If(E), LocalGet(3)]);
                    flag!("isIcon");
                    c.extend([I32Eqz, call!(FRAME, "setIcon", "(Z)V"), End]);
                } else if command == "maximizeAction" {
                    flag!("isMaximizable");
                    c.push(If(E));
                    flag!("isMaximum");
                    flag!("isIcon");
                    c.extend([
                        I32And,
                        If(E),
                        LocalGet(3),
                        I32Const(0),
                        call!(FRAME, "setIcon", "(Z)V"),
                        Else,
                        LocalGet(3),
                    ]);
                    flag!("isMaximum");
                    c.extend([I32Eqz, call!(FRAME, "setMaximum", "(Z)V"), End, End]);
                } else {
                    flag!("isMaximizable");
                    flag!("isMaximum");
                    c.extend([I32And, If(E)]);
                    flag!("isIcon");
                    c.extend([
                        If(E),
                        LocalGet(3),
                        I32Const(0),
                        call!(FRAME, "setIcon", "(Z)V"),
                        Else,
                        LocalGet(3),
                        I32Const(0),
                        call!(FRAME, "setMaximum", "(Z)V"),
                        End,
                        Else,
                    ]);
                    flag!("isIconifiable");
                    flag!("isIcon");
                    c.extend([
                        I32And,
                        If(E),
                        LocalGet(3),
                        I32Const(0),
                        call!(FRAME, "setIcon", "(Z)V"),
                        End,
                        End,
                    ]);
                }
                c.extend([
                    End,
                    RefNull(NULL_REF),
                    End,
                    LocalTee(2),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(2),
                    RefTestNonNull(HeapType::Concrete(
                        l.classes.load("java/beans/PropertyVetoException")?,
                    )),
                    I32Eqz,
                    If(E),
                    LocalGet(2),
                    Throw(exceptions::TAG),
                    End,
                    End,
                ]);
            }
        }
        _ => unreachable!(),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
