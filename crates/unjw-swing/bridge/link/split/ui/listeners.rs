//! Property, keyboard and focus listeners for the installed split pane delegate.
use super::*;
use unjw_swing::api::{
    UTILITIES,
    action::{ACTION, STROKE},
    maps::{ACTION_MAP, INPUT, UI_METHODS},
};
const NAMES: [&str; 8] = [
    "negativeIncrement",
    "positiveIncrement",
    "selectMin",
    "selectMax",
    "startResize",
    "toggleFocus",
    "focusOutForward",
    "focusOutBackward",
];
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    ops!(l, class, m, n, c);
    nonnull(0, l, &mut c);
    match k {
        "<init>" if n == sp::ACTIONS => {
            c.extend([
                LocalGet(0),
                LocalGet(1),
                ctor!(ACTION, "(Ljava/lang/String;)V", class),
            ]);
            put!("command", "I", LocalGet(2));
        }
        "<init>" => put!("this$0", BASIC_TYPE, LocalGet(1)),
        "focusGained" | "focusLost" => {
            get!("this$0", BASIC_TYPE);
            c.extend([
                I32Const((k == "focusGained").into()),
                call!(BASIC, "focusChanged", "(Z)V"),
            ]);
        }
        "focusChanged" => {
            put!("dividerKeyboardResize", "Z", LocalGet(1));
            pane!();
            c.push(call!(AWT, "repaint", "()V"));
        }
        "propertyChange" => {
            get!("this$0", BASIC_TYPE);
            c.extend([LocalGet(1), call!(BASIC, "applyProperty", sp::EVENT)]);
        }
        "applyProperty" => {
            locals.push(PAYLOAD);
            let event = "java/beans/PropertyChangeEvent";
            c.extend([
                LocalGet(1),
                call!(event, "getSource", "()Ljava/lang/Object;"),
            ]);
            pane!();
            c.extend([
                RefEq,
                I32Eqz,
                If(EMPTY),
                Return,
                End,
                LocalGet(1),
                call!(event, "getPropertyName", "()Ljava/lang/String;"),
                LocalSet(2),
            ]);
            for key in ["orientation", "continuousLayout", "dividerSize"] {
                c.extend([
                    lit!(key),
                    LocalGet(2),
                    call!("java/lang/String", "equals", "(Ljava/lang/Object;)Z"),
                    If(EMPTY),
                ]);
                match key {
                    "orientation" => {
                        c.push(LocalGet(0));
                        pane!();
                        c.extend([
                            call!(PANE, "getOrientation", "()I"),
                            call!(BASIC, "setOrientation", "(I)V"),
                            LocalGet(0),
                            call!(BASIC, "resetLayoutManager", "()V"),
                        ]);
                    }
                    "continuousLayout" => {
                        c.push(LocalGet(0));
                        pane!();
                        c.extend([
                            call!(PANE, "isContinuousLayout", "()Z"),
                            call!(BASIC, "setContinuousLayout", "(Z)V"),
                            LocalGet(0),
                            call!(BASIC, "isContinuousLayout", "()Z"),
                            I32Eqz,
                        ]);
                        get!("nonContinuousLayoutDivider", COMPONENT_TYPE);
                        c.extend([
                            RefIsNull,
                            I32And,
                            If(EMPTY),
                            LocalGet(0),
                            LocalGet(0),
                            call!(BASIC, "createDefaultNonContinuousLayoutDivider", GET),
                            call!(BASIC, "setNonContinuousLayoutDivider", PUT),
                            End,
                        ]);
                    }
                    _ => {
                        get!("divider", DIV_TYPE);
                        pane!();
                        c.extend([
                            call!(PANE, "getDividerSize", "()I"),
                            call!(DIVIDER, "setDividerSize", "(I)V"),
                            LocalGet(0),
                            cast(class),
                        ]);
                        get!("divider", DIV_TYPE);
                        c.extend([
                            call!(DIVIDER, "getDividerSize", "()I"),
                            set!("dividerSize", "I"),
                        ]);
                        pane!();
                        c.push(call!(AWT, "revalidate", "()V"));
                        pane!();
                        c.push(call!(AWT, "repaint", "()V"));
                    }
                }
                c.push(End);
            }
        }
        "installListeners" | "uninstallListeners" => {
            let install = k == "installListeners";
            for (key, d, suffix) in [
                ("propertyChangeListener", sp::PROP, "PropertyChange"),
                ("focusListener", sp::FL, "Focus"),
            ] {
                if install {
                    c.extend([
                        LocalGet(0),
                        cast(class),
                        LocalGet(0),
                        call!(BASIC, &format!("create{suffix}Listener"), &format!("(){d}")),
                        set!(key, d),
                    ]);
                }
                get!(key, d);
                c.extend([RefIsNull, I32Eqz, If(EMPTY)]);
                pane!();
                get!(key, d);
                let verb = if install { "add" } else { "remove" };
                c.extend([
                    call!(AWT, &format!("{verb}{suffix}Listener"), &format!("({d})V")),
                    End,
                ]);
                if !install {
                    put!(key, d, RefNull(NULL_REF));
                }
            }
        }
        "installKeyboardActions" | "uninstallKeyboardActions" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD]);
            if k == "installKeyboardActions" {
                c.extend([
                    lit!("SplitPane.ancestorInputMap"),
                    static_call!(
                        laf::MANAGER,
                        "get",
                        "(Ljava/lang/Object;)Ljava/lang/Object;"
                    ),
                    LocalTee(1),
                    RefIsNull,
                    If(EMPTY),
                ]);
                make!("javax/swing/plaf/InputMapUIResource", 1);
                c.push(Drop);
                for (stroke, i) in [
                    ("LEFT", 0),
                    ("UP", 0),
                    ("RIGHT", 1),
                    ("DOWN", 1),
                    ("KP_LEFT", 0),
                    ("KP_UP", 0),
                    ("KP_RIGHT", 1),
                    ("KP_DOWN", 1),
                    ("HOME", 2),
                    ("END", 3),
                    ("F8", 4),
                    ("F6", 5),
                    ("ctrl TAB", 6),
                    ("ctrl shift TAB", 7),
                ] {
                    c.extend([
                        LocalGet(1),
                        lit!(stroke),
                        static_call!(
                            STROKE,
                            "getKeyStroke",
                            "(Ljava/lang/String;)Ljavax/swing/KeyStroke;"
                        ),
                        lit!(NAMES[i]),
                        call!(INPUT, "put", "(Ljavax/swing/KeyStroke;Ljava/lang/Object;)V"),
                    ]);
                }
                c.push(End);
                make!("javax/swing/plaf/ActionMapUIResource", 2);
                c.push(Drop);
                let ty = l.allocate(class, sp::ACTIONS)?;
                for (i, key) in NAMES.into_iter().enumerate() {
                    c.extend([
                        l.new_object(ty),
                        LocalTee(3),
                        lit!(key),
                        I32Const(i as i32),
                        ctor!(sp::ACTIONS, sp::ACTION_INIT, ty),
                        LocalGet(2),
                        lit!(key),
                        LocalGet(3),
                        call!(
                            ACTION_MAP,
                            "put",
                            "(Ljava/lang/Object;Ljavax/swing/Action;)V"
                        ),
                    ]);
                }
            }
            pane!();
            c.extend([
                I32Const(1),
                LocalGet(1),
                static_call!(UTILITIES, UI_METHODS[2].0, UI_METHODS[2].1),
            ]);
            pane!();
            c.extend([
                LocalGet(2),
                static_call!(UTILITIES, UI_METHODS[3].0, UI_METHODS[3].1),
            ]);
        }
        "actionPerformed" => {
            if n == sp::ACTIONS {
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(1),
                    call!(
                        "java/awt/event/ActionEvent",
                        "getSource",
                        "()Ljava/lang/Object;"
                    ),
                    call!(PANE, "getUI", READ_UI),
                    LocalTee(2),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(BASIC)?)),
                    I32Eqz,
                    If(EMPTY),
                    Return,
                    End,
                    LocalGet(2),
                ]);
                get!("command", "I");
            } else {
                get!("this$0", BASIC_TYPE);
                c.push(I32Const(
                    sp::KEYS
                        .iter()
                        .position(|(_, ty)| *ty == n)
                        .context("split keyboard action")? as i32,
                ));
            }
            c.push(call!(BASIC, "keyPressed", "(I)V"));
        }
        "keyPressed" => {
            locals.extend([PAYLOAD, I]);
            for (i, key) in [(6, "transferFocus"), (7, "transferFocusBackward")] {
                c.extend([LocalGet(1), I32Const(i), I32Eq, If(EMPTY)]);
                pane!();
                c.extend([call!(AWT, key, "()V"), Return, End]);
            }
            c.extend([LocalGet(1), I32Const(5), I32Eq, If(EMPTY)]);
            pane!();
            c.extend([
                call!(PANE, "getLeftComponent", GET),
                LocalTee(2),
                RefIsNull,
                If(INT),
                I32Const(1),
                Else,
                LocalGet(2),
                call!(AWT, "isFocusOwner", "()Z"),
                End,
                If(EMPTY),
            ]);
            pane!();
            c.extend([
                call!(PANE, "getRightComponent", GET),
                LocalSet(2),
                End,
                LocalGet(2),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(2),
                call!(AWT, "requestFocus", "()V"),
                End,
                Return,
                End,
            ]);
            get!("dividerKeyboardResize", "Z");
            c.extend([
                I32Eqz,
                If(EMPTY),
                LocalGet(1),
                I32Const(4),
                I32Eq,
                If(EMPTY),
            ]);
            pane!();
            c.extend([
                call!(AWT, "requestFocus", "()V"),
                End,
                Return,
                End,
                LocalGet(1),
                I32Const(4),
                I32Eq,
                If(EMPTY),
                Return,
                End,
            ]);
            c.extend([
                LocalGet(1),
                I32Const(2),
                I32LtS,
                If(EMPTY),
                I32Const(0),
                LocalGet(0),
            ]);
            pane!();
            c.extend([
                call!(BASIC, "getDividerLocation", LOCATION),
                I32Const(3),
                I32Const(-3),
                LocalGet(1),
                Select,
                I32Add,
                static_call!("java/lang/Math", "max", "(II)I"),
                LocalSet(3),
                End,
                LocalGet(1),
                I32Const(3),
                I32Eq,
                If(EMPTY),
            ]);
            pane!();
            c.extend([call!(CONT, "getInsets", INSETS), LocalSet(2)]);
            get!("orientation", "I");
            c.push(If(INT));
            pane!();
            c.push(call!(AWT, "getWidth", "()I"));
            object!(INS, 2, "right");
            c.extend([I32Sub, Else]);
            pane!();
            c.push(call!(AWT, "getHeight", "()I"));
            object!(INS, 2, "bottom");
            c.extend([I32Sub, End, LocalSet(3), End]);
            pane!();
            c.extend([LocalGet(3), call!(PANE, "setDividerLocation", "(I)V")]);
        }
        _ => {
            let name = match k {
                "createPropertyChangeListener" => sp::PROPERTY,
                "createFocusListener" => sp::FOCUS,
                _ => {
                    sp::KEYS
                        .iter()
                        .find(|(s, _)| k == format!("createKeyboard{s}Listener"))
                        .context("split listener")?
                        .1
                }
            };
            let ty = l.allocate(class, name)?;
            locals.push(PAYLOAD);
            c.extend([
                l.new_object(ty),
                LocalTee(1),
                LocalGet(0),
                ctor!(name, SET_BASIC, ty),
                LocalGet(1),
            ]);
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
