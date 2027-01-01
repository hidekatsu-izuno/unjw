//! Ancestor bindings and the legacy action subclasses share one frame-state path.
use super::*;
use unjw_swing::api::{
    UTILITIES,
    action::{ACTION, STROKE},
    frame::desktop::actions as spec,
    maps::{ACTION_MAP, INPUT, UI_METHODS},
};
const BINDINGS: &[(&str, &[&str])] = &[
    ("restore", &["ctrl F5"]),
    ("close", &["ctrl F4"]),
    ("minimize", &["ctrl F9"]),
    ("maximize", &["ctrl F10"]),
    ("selectNextFrame", &["ctrl F6", "ctrl TAB", "ctrl alt F6"]),
    ("selectPreviousFrame", &["shift ctrl alt F6"]),
    ("navigateNext", &["ctrl F12"]),
    ("navigatePrevious", &["shift ctrl F12"]),
    ("escape", &["ESCAPE"]),
    ("move", &["ctrl F7"]),
    ("resize", &["ctrl F8"]),
    ("left", &["LEFT", "KP_LEFT"]),
    ("right", &["RIGHT", "KP_RIGHT"]),
    ("up", &["UP", "KP_UP"]),
    ("down", &["DOWN", "KP_DOWN"]),
    ("shrinkLeft", &["shift LEFT", "shift KP_LEFT"]),
    ("shrinkRight", &["shift RIGHT", "shift KP_RIGHT"]),
    ("shrinkUp", &["shift UP", "shift KP_UP"]),
    ("shrinkDown", &["shift DOWN", "shift KP_DOWN"]),
];
const E: BlockType = BlockType::Empty;
const INT: ValType = ValType::I32;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let k = m.name.as_str();
    let n = m.class.as_str();
    let mut locals = vec![];
    let mut c = vec![];
    nonnull(0, l, &mut c);
    let basic = l.classes.load(BASIC)?;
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
    macro_rules! new {($t:expr,$d:expr,$i:expr $(,$v:expr)*)=>{{
 let ty=l.allocate(class,$t)?;
 let ctor=l.construct(class,&method($t,"<init>",$d),ty,ty)?.context("desktop action dependency")?;
 c.extend([l.new_object(ty),LocalTee($i),$($v,)*Call(ctor)]);
 }};}
    match k {
        "<init>" => {
            let base = l.classes.load(ACTION)?;
            let ctor = l
                .construct(
                    class,
                    &method(
                        ACTION,
                        "<init>",
                        if n == spec::ACTIONS {
                            "(Ljava/lang/String;)V"
                        } else {
                            "()V"
                        },
                    ),
                    base,
                    class,
                )?
                .context("desktop action")?;
            c.push(LocalGet(0));
            if n == spec::ACTIONS {
                c.push(LocalGet(2));
            }
            c.push(Call(ctor));
            put!("this$0", UI_TYPE, LocalGet(1));
            if n == spec::ACTIONS {
                put!("command", "I", LocalGet(3));
            } else {
                put!(
                    "command",
                    "I",
                    I32Const(spec::NESTED_ACTIONS.iter().position(|&v| v == n).unwrap() as i32)
                );
            }
        }
        "installKeyboardActions" | "uninstallKeyboardActions" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, INT]);
            let install = k == "installKeyboardActions";
            if install {
                new!("javax/swing/plaf/ActionMapUIResource", "()V", 1);
                c.extend([
                    lit!("Desktop.ancestorInputMap"),
                    stat!(
                        look::MANAGER,
                        "get",
                        "(Ljava/lang/Object;)Ljava/lang/Object;"
                    ),
                    LocalTee(2),
                    RefIsNull,
                    LocalTee(4),
                    If(E),
                ]);
                new!("javax/swing/plaf/InputMapUIResource", "()V", 2);
                c.push(End);
                for (i, &(name, keys)) in BINDINGS.iter().enumerate() {
                    new!(
                        spec::ACTIONS,
                        spec::INIT,
                        3,
                        LocalGet(0),
                        lit!(name),
                        I32Const(i as i32)
                    );
                    c.extend([
                        LocalGet(1),
                        lit!(name),
                        LocalGet(3),
                        call!(
                            ACTION_MAP,
                            "put",
                            "(Ljava/lang/Object;Ljavax/swing/Action;)V"
                        ),
                        LocalGet(4),
                        If(E),
                    ]);
                    for s in keys {
                        c.extend([
                            LocalGet(2),
                            lit!(s),
                            stat!(
                                STROKE,
                                "getKeyStroke",
                                "(Ljava/lang/String;)Ljavax/swing/KeyStroke;"
                            ),
                            lit!(name),
                            call!(INPUT, "put", "(Ljavax/swing/KeyStroke;Ljava/lang/Object;)V"),
                        ]);
                    }
                    c.push(End);
                }
            } else {
                c.extend([
                    LocalGet(0),
                    call!(BASIC, "unregisterKeyboardActions", "()V"),
                ]);
            }
            get!("desktop", DESKTOP);
            c.extend([
                I32Const(1),
                LocalGet(2),
                stat!(UTILITIES, UI_METHODS[2].0, UI_METHODS[2].1),
            ]);
            get!("desktop", DESKTOP);
            c.extend([
                LocalGet(1),
                stat!(UTILITIES, UI_METHODS[3].0, UI_METHODS[3].1),
            ]);
            if install {
                c.extend([LocalGet(0), call!(BASIC, "registerKeyboardActions", "()V")]);
            }
        }
        "paint" | "registerKeyboardActions" | "unregisterKeyboardActions" => {}
        "actionPerformed" => {
            get!("this$0", UI_TYPE);
            c.extend([
                LocalGet(1),
                call!(
                    "java/awt/event/ActionEvent",
                    "getSource",
                    "()Ljava/lang/Object;"
                ),
            ]);
            get!("command", "I");
            c.push(call!(BASIC, "perform", "(Ljavax/swing/JDesktopPane;I)V"));
        }
        "accept" | "isEnabled" => {
            let accept = k == "accept";
            let tmp = if accept { 2 } else { 1 };
            locals.push(PAYLOAD);
            if accept {
                let desktop = l.classes.load(PANE)?;
                c.push(LocalGet(1));
                l.type_test(desktop, &mut c);
                c.extend([I32Eqz, If(E), I32Const(0), Return, End]);
            }
            for command in if accept { [4, 5] } else { [0, 4] } {
                get!("command", "I");
                c.extend([I32Const(command), I32Eq, If(E), I32Const(1), Return, End]);
            }
            if accept {
                c.push(LocalGet(1));
            } else {
                get!("this$0", UI_TYPE);
                c.push(LocalSet(tmp));
                field(
                    basic,
                    read_slot(l, class, m, BASIC, "desktop", DESKTOP)?,
                    tmp,
                    &mut c,
                );
            }
            c.extend([
                call!(PANE, "getSelectedFrame", GET),
                LocalTee(tmp),
                RefIsNull,
                If(E),
                I32Const(0),
                Return,
                End,
            ]);
            for (id, attr) in [
                (1, "isClosable"),
                (2, "isIconifiable"),
                (3, "isMaximizable"),
                (10, "isResizable"),
            ] {
                get!("command", "I");
                c.extend([
                    I32Const(id),
                    I32Eq,
                    If(E),
                    LocalGet(tmp),
                    call!(FRAME, attr, "()Z"),
                    Return,
                    End,
                ]);
            }
            c.push(I32Const(1));
        }
        "installDesktopManager" | "uninstallDesktopManager" => c.extend([
            LocalGet(0),
            Call(l.special_call(class, &method(BASIC, k, "()V"), false)?.0),
        ]),
        _ => return perform(l, class, m),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}

fn perform<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, BASIC, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($k:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, BASIC, $k, $d)?),
            ])
        };
    }
    macro_rules! when {
        ($id:expr) => {
            c.extend([LocalGet(2), I32Const($id), I32Eq, If(E)])
        };
    }
    if m.name == "transform" {
        get!("sourceFrame", TYPE);
        c.extend([
            LocalGet(1),
            RefEq,
            I32Eqz,
            LocalGet(1),
            call!(FRAME, "isFocusOwner", "()Z"),
            I32Eqz,
            I32Or,
            If(E),
            Return,
            End,
        ]);
        get!("operation", "I");
        c.extend([
            I32Const(10),
            I32Eq,
            LocalTee(3),
            LocalGet(1),
            call!(FRAME, "isResizable", "()Z"),
            I32Eqz,
            I32And,
            If(E),
            Return,
            End,
        ]);
        for (k, i) in [("getX", 4), ("getY", 5), ("getWidth", 6), ("getHeight", 7)] {
            c.extend([LocalGet(1), call!(FRAME, k, "()I"), LocalSet(i)]);
        }
        let dim = l.classes.load("java/awt/Dimension")?;
        for (id, pos, size, delta) in [
            (11, 4, 6, -10),
            (12, 4, 6, 10),
            (13, 5, 7, -10),
            (14, 5, 7, 10),
        ] {
            when!(id);
            c.extend([
                LocalGet(3),
                If(E),
                LocalGet(size),
                I32Const(10),
                I32Add,
                LocalSet(size),
            ]);
            if delta < 0 {
                c.extend([LocalGet(pos), I32Const(delta), I32Add, LocalSet(pos)]);
            }
            c.extend([
                Else,
                LocalGet(pos),
                I32Const(delta),
                I32Add,
                LocalSet(pos),
                End,
                End,
            ]);
            when!(id + 4);
            c.extend([
                LocalGet(3),
                If(E),
                LocalGet(1),
                call!(FRAME, "getMinimumSize", "()Ljava/awt/Dimension;"),
                LocalSet(8),
                LocalGet(size),
            ]);
            field(
                dim,
                read_slot(
                    l,
                    class,
                    m,
                    "java/awt/Dimension",
                    if size == 6 { "width" } else { "height" },
                    "I",
                )?,
                8,
                &mut c,
            );
            c.extend([
                I32Sub,
                LocalTee(9),
                I32Const(10),
                I32GtS,
                If(E),
                I32Const(10),
                LocalSet(9),
                End,
                LocalGet(size),
                LocalGet(9),
                I32Sub,
                LocalSet(size),
            ]);
            if delta > 0 {
                c.extend([LocalGet(pos), LocalGet(9), I32Add, LocalSet(pos)]);
            }
            c.extend([End, End]);
        }
        c.extend([
            LocalGet(1),
            LocalGet(4),
            LocalGet(5),
            LocalGet(6),
            LocalGet(7),
            call!(FRAME, "setBounds", "(IIII)V"),
            End,
        ]);
        return Ok(Body::new(vec![INT, INT, INT, INT, INT, PAYLOAD, INT], c));
    }
    for id in [4, 5] {
        when!(id);
        c.extend([
            LocalGet(1),
            I32Const(i32::from(id == 4)),
            call!(PANE, "selectFrame", "(Z)Ljavax/swing/JInternalFrame;"),
            Drop,
            Return,
            End,
        ]);
    }
    for (id, k) in [(6, "transferFocus"), (7, "transferFocusBackward")] {
        when!(id);
        c.extend([LocalGet(1), call!(PANE, k, "()V"), Return, End]);
    }
    when!(8);
    put!("sourceFrame", TYPE, RefNull(NULL_REF));
    put!("operation", "I", I32Const(0));
    c.extend([Return, End]);
    c.extend([
        LocalGet(1),
        call!(PANE, "getSelectedFrame", GET),
        LocalTee(3),
        RefIsNull,
        If(E),
        Return,
        End,
    ]);
    for id in [9, 10] {
        when!(id);
        if id == 10 {
            c.extend([
                LocalGet(3),
                call!(FRAME, "isResizable", "()Z"),
                I32Eqz,
                If(E),
                Return,
                End,
            ]);
        }
        put!("sourceFrame", TYPE, LocalGet(3));
        put!("operation", "I", LocalGet(2));
        c.extend([
            LocalGet(3),
            call!(FRAME, "requestFocus", "()V"),
            Return,
            End,
        ]);
    }
    c.extend([
        LocalGet(2),
        I32Const(10),
        I32GtS,
        If(E),
        LocalGet(0),
        LocalGet(3),
        LocalGet(2),
        call!(BASIC, "transform", "(Ljavax/swing/JInternalFrame;I)V"),
        Return,
        End,
    ]);
    when!(1);
    c.extend([
        LocalGet(3),
        call!(FRAME, "doDefaultCloseAction", "()V"),
        Return,
        End,
    ]);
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
    when!(0);
    c.extend([
        LocalGet(3),
        call!(FRAME, "isIcon", "()Z"),
        If(E),
        LocalGet(3),
        I32Const(0),
        call!(FRAME, "setIcon", "(Z)V"),
        Else,
        LocalGet(3),
        call!(FRAME, "isMaximum", "()Z"),
        If(E),
        LocalGet(3),
        I32Const(0),
        call!(FRAME, "setMaximum", "(Z)V"),
        End,
        End,
        LocalGet(3),
        I32Const(1),
        call!(FRAME, "setSelected", "(Z)V"),
        End,
    ]);
    when!(2);
    c.extend([
        LocalGet(3),
        call!(FRAME, "isIcon", "()Z"),
        I32Eqz,
        If(E),
        LocalGet(3),
        I32Const(1),
        call!(FRAME, "setIcon", "(Z)V"),
        End,
        End,
    ]);
    when!(3);
    c.extend([
        LocalGet(3),
        call!(FRAME, "isMaximum", "()Z"),
        I32Eqz,
        If(E),
        LocalGet(3),
        call!(FRAME, "isIcon", "()Z"),
        If(E),
        LocalGet(3),
        I32Const(0),
        call!(FRAME, "setIcon", "(Z)V"),
        End,
        LocalGet(3),
        I32Const(1),
        call!(FRAME, "setMaximum", "(Z)V"),
        End,
        End,
    ]);
    c.extend([
        End,
        RefNull(NULL_REF),
        End,
        LocalTee(4),
        RefIsNull,
        I32Eqz,
        If(E),
        LocalGet(4),
        RefTestNonNull(HeapType::Concrete(
            l.classes.load("java/beans/PropertyVetoException")?,
        )),
        I32Eqz,
        If(E),
        LocalGet(4),
        Throw(exceptions::TAG),
        End,
        End,
        End,
    ]);
    Ok(Body::new(vec![PAYLOAD, PAYLOAD], c))
}
