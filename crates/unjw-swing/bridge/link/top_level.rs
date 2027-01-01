//! Keep window ownership and graphics-device checks in AWT. Swing supplies
//! the root pane, close policy, client decorations and accessibility hooks.
use super::*;
use unjw_swing::api::{
    accessible::AWT_CONTEXT, component::COMPONENT, laf, root::ROOT, top_level::*, transfer,
};
const COMP: &str = "java/awt/Component";
const CONT: &str = "java/awt/Container";
const CTX: &str = "javax/accessibility/AccessibleContext";
const E: BlockType = BlockType::Empty;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let (owner, parent, init, context) = info(n).context("top level container")?;
    let closable = matches!(owner, FRAME | DIALOG);
    let mut c = vec![];
    let mut locals = vec![];
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    macro_rules! stat {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($t, $k, $d), false)?)
        };
    }
    macro_rules! direct {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.special_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, n, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($k:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, n, $k, $d)?),
            ])
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! constant {
        ($t:expr,$k:expr) => {{
            let id = l.classes.load($t)?;
            let idx = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: $t.into(),
                        name: $k.into(),
                        descriptor: format!("L{};", $t),
                    },
                    true,
                    false,
                )?
                .index;
            c.extend([Call(l.initialize(id)), GlobalGet(idx)]);
        }};
    }
    macro_rules! ctor {
        ($t:expr,$d:expr,$id:expr) => {{
            let ty = l.classes.load($t)?;
            Call(
                l.construct(class, &method($t, "<init>", $d), ty, $id)?
                    .context("window constructor")?,
            )
        }};
    }
    if k.ends_with("LookAndFeelDecorated") {
        let set = k.starts_with("set");
        let idx = l
            .field(
                class,
                m,
                &FieldRef {
                    class: n.into(),
                    name: "decorated".into(),
                    descriptor: "Z".into(),
                },
                true,
                set,
            )?
            .index;
        if set {
            c.extend([LocalGet(0), GlobalSet(idx)]);
        } else {
            c.push(GlobalGet(idx));
        }
        c.push(End);
        return Ok(Body::new(locals, c));
    }
    nonnull(0, l, &mut c);
    if n == context {
        let host = format!("L{owner};");
        match k {
            "<init>" => {
                let (base, desc) = context_parent(owner);
                c.extend([LocalGet(0), LocalGet(1), ctor!(base, desc, class)]);
                put!("host", &host, LocalGet(1));
            }
            "getAccessibleRole" => constant!(
                "javax/accessibility/AccessibleRole",
                match owner {
                    FRAME => "FRAME",
                    DIALOG => "DIALOG",
                    _ => "WINDOW",
                }
            ),
            "getAccessibleName" => {
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(0),
                    direct!(CTX, k, d),
                    LocalTee(1),
                    RefIsNull,
                    If(BlockType::Result(PAYLOAD)),
                ]);
                get!("host", &host);
                c.extend([call!(owner, "getTitle", STRING), Else, LocalGet(1), End]);
            }
            "getAccessibleStateSet" => {
                locals.push(PAYLOAD);
                c.extend([LocalGet(0), direct!(AWT_CONTEXT, k, d), LocalSet(1)]);
                for (method_name, state) in [
                    ("isResizable", "RESIZABLE"),
                    ("isActive", "ACTIVE"),
                    ("isModal", "MODAL"),
                ] {
                    if method_name == "isModal" && owner != DIALOG {
                        continue;
                    }
                    get!("host", &host);
                    c.extend([call!(owner, method_name, "()Z"), If(E), LocalGet(1)]);
                    constant!("javax/accessibility/AccessibleState", state);
                    c.extend([
                        call!(
                            "javax/accessibility/AccessibleStateSet",
                            "add",
                            "(Ljavax/accessibility/AccessibleState;)Z"
                        ),
                        Drop,
                        End,
                    ]);
                }
                c.push(LocalGet(1));
            }
            _ => bail!("unknown window context {m:?}"),
        }
        c.push(End);
        return Ok(Body::new(locals, c));
    }
    match k {
        "<init>" => {
            c.push(LocalGet(0));
            let desc = match (n, d) {
                (WINDOW, "()V") => {
                    c.push(RefNull(NULL_REF));
                    "(Ljava/awt/Window;)V"
                }
                (WINDOW, "(Ljava/awt/GraphicsConfiguration;)V") => {
                    c.extend([RefNull(NULL_REF), LocalGet(1)]);
                    "(Ljava/awt/Window;Ljava/awt/GraphicsConfiguration;)V"
                }
                (DIALOG, "()V") => {
                    c.push(RefNull(NULL_REF));
                    "(Ljava/awt/Frame;)V"
                }
                (DIALOG, "(Ljava/awt/Dialog;Z)V") => {
                    c.extend([LocalGet(1), lit!(""), LocalGet(2)]);
                    "(Ljava/awt/Dialog;Ljava/lang/String;Z)V"
                }
                _ => {
                    for i in 1..=l.signature(d)?.params.len() {
                        c.push(LocalGet(i as u32));
                    }
                    d
                }
            };
            c.push(ctor!(parent, desc, class));
            if closable {
                put!("defaultCloseOperation", "I", I32Const(1));
            }
            c.extend([
                LocalGet(0),
                if n == APPLET {
                    direct!(owner, init, "()V")
                } else {
                    call!(owner, init, "()V")
                },
            ]);
        }
        "frameInit" | "dialogInit" | "windowInit" | "appletInit" => {
            if closable {
                c.extend([
                    LocalGet(0),
                    I64Const(72),
                    call!(COMP, "enableEvents", "(J)V"),
                ]);
            }
            if n == APPLET {
                for (setter, color) in [("setForeground", "black"), ("setBackground", "white")] {
                    c.push(LocalGet(0));
                    constant!("java/awt/Color", color);
                    c.push(call!(COMP, setter, "(Ljava/awt/Color;)V"));
                }
                let layout = "java/awt/BorderLayout";
                let ty = l.allocate(class, layout)?;
                locals.push(PAYLOAD);
                c.extend([
                    l.new_object(ty),
                    LocalTee(1),
                    ctor!(layout, "()V", ty),
                    LocalGet(0),
                    LocalGet(1),
                    call!(owner, "setLayout", "(Ljava/awt/LayoutManager;)V"),
                ]);
            }
            c.extend([
                LocalGet(0),
                stat!(COMPONENT, "getDefaultLocale", "()Ljava/util/Locale;"),
                call!(owner, "setLocale", "(Ljava/util/Locale;)V"),
                LocalGet(0),
                LocalGet(0),
                call!(owner, "createRootPane", GET_ROOT),
                call!(owner, "setRootPane", SET_ROOT),
            ]);
            if closable {
                c.extend([
                    LocalGet(0),
                    lit!("control"),
                    stat!(
                        laf::MANAGER,
                        "getColor",
                        "(Ljava/lang/Object;)Ljava/awt/Color;"
                    ),
                    call!(owner, "setBackground", "(Ljava/awt/Color;)V"),
                ]);
            }
            c.extend([
                LocalGet(0),
                I32Const(1),
                call!(owner, "setRootPaneCheckingEnabled", "(Z)V"),
            ]);
            if closable {
                c.extend([
                    stat!(owner, "isDefaultLookAndFeelDecorated", "()Z"),
                    If(E),
                    stat!(
                        laf::MANAGER,
                        "getLookAndFeel",
                        "()Ljavax/swing/LookAndFeel;"
                    ),
                    call!(
                        "javax/swing/LookAndFeel",
                        "getSupportsWindowDecorations",
                        "()Z"
                    ),
                    If(E),
                    LocalGet(0),
                    I32Const(1),
                    call!(owner, "setUndecorated", "(Z)V"),
                    LocalGet(0),
                    call!(owner, "getRootPane", GET_ROOT),
                    I32Const(if n == FRAME { 1 } else { 2 }),
                    call!(ROOT, "setWindowDecorationStyle", "(I)V"),
                    End,
                    End,
                ]);
            }
            let keyboard = "java/awt/KeyboardFocusManager";
            c.extend([
                LocalGet(0),
                stat!(
                    keyboard,
                    "getCurrentKeyboardFocusManager",
                    "()Ljava/awt/KeyboardFocusManager;"
                ),
                call!(
                    keyboard,
                    "getDefaultFocusTraversalPolicy",
                    "()Ljava/awt/FocusTraversalPolicy;"
                ),
                call!(
                    owner,
                    "setFocusTraversalPolicy",
                    "(Ljava/awt/FocusTraversalPolicy;)V"
                ),
            ]);
        }
        "getRootPane" => get!("rootPane", ROOT_REF),
        "createRootPane" => {
            locals.push(PAYLOAD);
            let id = l.allocate(class, ROOT)?;
            c.extend([
                Call(l.initialize(id)),
                l.new_object(id),
                LocalTee(1),
                ctor!(ROOT, "()V", id),
                LocalGet(1),
                I32Const(1),
                call!(ROOT, "setOpaque", "(Z)V"),
                LocalGet(1),
            ]);
        }
        "isRootPaneCheckingEnabled" => get!(CHECK, "Z"),
        "setRootPaneCheckingEnabled" => put!(CHECK, "Z", LocalGet(1)),
        "setRootPane" => {
            locals.extend([PAYLOAD, ValType::I32]);
            get!("rootPane", ROOT_REF);
            c.extend([
                LocalTee(2),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(0),
                LocalGet(2),
                call!(owner, "remove", "(Ljava/awt/Component;)V"),
                End,
            ]);
            put!("rootPane", ROOT_REF, LocalGet(1));
            c.extend([
                LocalGet(1),
                RefIsNull,
                If(E),
                Return,
                End,
                LocalGet(0),
                call!(owner, "isRootPaneCheckingEnabled", "()Z"),
                LocalSet(3),
                Block(BlockType::Result(PAYLOAD)),
                TryTable(
                    E,
                    std::borrow::Cow::Borrowed(&[wasm_encoder::Catch::One {
                        tag: exceptions::TAG,
                        label: 0,
                    }]),
                ),
                LocalGet(0),
                I32Const(0),
                call!(owner, "setRootPaneCheckingEnabled", "(Z)V"),
                LocalGet(0),
                LocalGet(1),
                lit!("Center"),
                call!(CONT, "add", "(Ljava/awt/Component;Ljava/lang/Object;)V"),
                End,
                RefNull(NULL_REF),
                End,
                LocalSet(2),
                LocalGet(0),
                LocalGet(3),
                call!(owner, "setRootPaneCheckingEnabled", "(Z)V"),
                LocalGet(2),
                RefIsNull,
                If(E),
                Return,
                End,
                LocalGet(2),
                Throw(exceptions::TAG),
            ]);
        }
        "addImpl" | "setLayout" => {
            c.extend([
                LocalGet(0),
                call!(owner, "isRootPaneCheckingEnabled", "()Z"),
                If(E),
                LocalGet(0),
                call!(owner, "getContentPane", "()Ljava/awt/Container;"),
                LocalGet(1),
            ]);
            if k == "addImpl" {
                c.extend([LocalGet(2), LocalGet(3), call!(CONT, "add", d)]);
            } else {
                c.push(call!(CONT, k, d));
            }
            c.extend([Else, LocalGet(0), LocalGet(1)]);
            if k == "addImpl" {
                c.extend([LocalGet(2), LocalGet(3)]);
            }
            c.extend([direct!(CONT, k, d), End]);
        }
        "remove" => {
            get!("rootPane", ROOT_REF);
            c.extend([
                LocalGet(1),
                RefEq,
                If(E),
                LocalGet(0),
                LocalGet(1),
                direct!(CONT, k, d),
                Else,
                LocalGet(0),
                call!(owner, "getContentPane", "()Ljava/awt/Container;"),
                LocalGet(1),
                call!(CONT, k, d),
                End,
            ]);
        }
        "getContentPane" | "setContentPane" | "getLayeredPane" | "setLayeredPane"
        | "getGlassPane" | "setGlassPane" | "getJMenuBar" | "setJMenuBar" => {
            c.extend([LocalGet(0), call!(owner, "getRootPane", GET_ROOT)]);
            if k.starts_with("set") {
                c.push(LocalGet(1));
            }
            c.push(call!(ROOT, k, d));
        }
        "getDefaultCloseOperation" => get!("defaultCloseOperation", "I"),
        "setDefaultCloseOperation" => {
            locals.push(ValType::I32);
            c.extend([
                LocalGet(1),
                I32Const(if n == FRAME { 3 } else { 2 }),
                I32GtU,
                If(E),
            ]);
            let msg = if n == FRAME {
                "defaultCloseOperation must be one of: DO_NOTHING_ON_CLOSE, HIDE_ON_CLOSE, DISPOSE_ON_CLOSE, or EXIT_ON_CLOSE"
            } else {
                "defaultCloseOperation must be one of: DO_NOTHING_ON_CLOSE, HIDE_ON_CLOSE, or DISPOSE_ON_CLOSE"
            };
            let detail = lit!(msg);
            exceptions::throw_new_with_detail(
                l.exception(Builtin::IllegalArgumentException),
                [detail],
                &mut c,
            );
            c.push(End);
            get!("defaultCloseOperation", "I");
            c.push(LocalSet(2));
            put!("defaultCloseOperation", "I", LocalGet(1));
            c.extend([
                LocalGet(0),
                lit!("defaultCloseOperation"),
                LocalGet(2),
                LocalGet(1),
                call!(COMP, "firePropertyChange", "(Ljava/lang/String;II)V"),
            ]);
        }
        "processWindowEvent" => {
            locals.push(ValType::I32);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                direct!(parent, k, d),
                LocalGet(1),
                call!("java/awt/event/WindowEvent", "getID", "()I"),
                I32Const(201),
                I32Eq,
                If(E),
            ]);
            get!("defaultCloseOperation", "I");
            c.extend([
                LocalTee(2),
                I32Const(1),
                I32Eq,
                If(E),
                LocalGet(0),
                I32Const(0),
                call!(owner, "setVisible", "(Z)V"),
                End,
                LocalGet(2),
                I32Const(2),
                I32Eq,
                If(E),
                LocalGet(0),
                call!(owner, "dispose", "()V"),
                End,
            ]);
            if n == FRAME {
                c.extend([
                    LocalGet(2),
                    I32Const(3),
                    I32Eq,
                    If(E),
                    I32Const(0),
                    stat!("java/lang/System", "exit", "(I)V"),
                    End,
                ]);
            }
            c.push(End);
        }
        "getTransferHandler" => get!("transferHandler", transfer::HANDLER_TYPE),
        "setTransferHandler" => {
            locals.push(PAYLOAD);
            get!("transferHandler", transfer::HANDLER_TYPE);
            c.push(LocalSet(2));
            put!("transferHandler", transfer::HANDLER_TYPE, LocalGet(1));
            c.extend([
                LocalGet(0),
                lit!("transferHandler"),
                LocalGet(2),
                LocalGet(1),
                call!(
                    COMP,
                    "firePropertyChange",
                    "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V"
                ),
            ]);
        }
        "getAccessibleContext" => {
            let id = l.allocate(class, context)?;
            locals.push(PAYLOAD);
            get!("accessibleContext", CONTEXT);
            c.extend([
                LocalTee(1),
                RefIsNull,
                If(E),
                l.new_object(id),
                LocalTee(1),
                LocalGet(0),
                ctor!(context, &format!("(L{owner};)V"), id),
            ]);
            put!("accessibleContext", CONTEXT, LocalGet(1));
            c.extend([End, LocalGet(1)]);
        }
        "setIconImage" => c.extend([LocalGet(0), LocalGet(1), direct!(parent, k, d)]),
        "update" => c.extend([LocalGet(0), LocalGet(1), call!(owner, "paint", GRAPHICS)]),
        "getGraphics" => c.extend([LocalGet(0), direct!(parent, k, d)]),
        "repaint" => c.extend([
            LocalGet(0),
            LocalGet(1),
            LocalGet(2),
            LocalGet(3),
            LocalGet(4),
            LocalGet(5),
            direct!(parent, k, d),
        ]),
        "paramString" => {
            locals.push(PAYLOAD);
            let concat = call!(
                "java/lang/String",
                "concat",
                "(Ljava/lang/String;)Ljava/lang/String;"
            );
            c.push(lit!(""));
            if closable {
                c.extend([lit!(",defaultCloseOperation="), concat.clone()]);
                let options = [
                    "DO_NOTHING_ON_CLOSE",
                    "HIDE_ON_CLOSE",
                    "DISPOSE_ON_CLOSE",
                    "EXIT_ON_CLOSE",
                ];
                let count = if n == FRAME { 4 } else { 3 };
                for (i, s) in options.iter().take(count).enumerate() {
                    get!("defaultCloseOperation", "I");
                    c.extend([
                        I32Const(i as i32),
                        I32Eq,
                        If(BlockType::Result(PAYLOAD)),
                        lit!(s),
                        Else,
                    ]);
                }
                c.push(lit!(""));
                for _ in 0..count {
                    c.push(End);
                }
                c.push(concat.clone());
            }
            c.extend([lit!(",rootPane="), concat.clone()]);
            get!("rootPane", ROOT_REF);
            c.extend([
                LocalTee(1),
                RefIsNull,
                If(BlockType::Result(PAYLOAD)),
                lit!(""),
                Else,
                LocalGet(1),
                stat!(
                    "java/lang/String",
                    "valueOf",
                    "(Ljava/lang/Object;)Ljava/lang/String;"
                ),
                End,
                concat.clone(),
                lit!(",rootPaneCheckingEnabled="),
                concat.clone(),
            ]);
            get!(CHECK, "Z");
            c.extend([
                stat!("java/lang/String", "valueOf", "(Z)Ljava/lang/String;"),
                concat,
            ]);
        }
        _ => bail!("unknown top level method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
