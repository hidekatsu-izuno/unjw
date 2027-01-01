//! A tab action reads its current pane from the event source, like UIAction.
use super::*;
use unjw_swing::api::{
    UTILITIES,
    action::{ACTION, STROKE},
    maps::{ACTION_MAP, INPUT, UI_METHODS},
};
const NAMES: [&str; 14] = [
    "navigateNext",
    "navigatePrevious",
    "navigateRight",
    "navigateLeft",
    "navigateUp",
    "navigateDown",
    "navigatePageUp",
    "navigatePageDown",
    "requestFocus",
    "requestFocusForVisibleComponent",
    "setSelectedIndex",
    "selectTabWithFocus",
    "scrollTabsForwardAction",
    "scrollTabsBackwardAction",
];
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    ops!(l, class, m, n, c);
    nonnull(0, l, &mut c);
    match k {
        "installKeyboardActions" | "uninstallKeyboardActions" => {
            let install = k == "installKeyboardActions";
            locals.extend([PAYLOAD, PAYLOAD]);
            for (condition, suffix) in [(0, "focusInputMap"), (1, "ancestorInputMap")] {
                if install {
                    c.extend([
                        lit!(&format!("TabbedPane.{suffix}")),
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
                    for (key, command) in [
                        ("RIGHT", 2),
                        ("KP_RIGHT", 2),
                        ("LEFT", 3),
                        ("KP_LEFT", 3),
                        ("UP", 4),
                        ("KP_UP", 4),
                        ("DOWN", 5),
                        ("KP_DOWN", 5),
                        ("ctrl DOWN", 9),
                        ("ctrl KP_DOWN", 9),
                        ("ctrl PAGE_UP", 6),
                        ("ctrl PAGE_DOWN", 7),
                        ("ctrl UP", 8),
                        ("ctrl KP_UP", 8),
                    ] {
                        if (condition == 1) != matches!(command, 6..=8) {
                            continue;
                        }
                        c.extend([
                            LocalGet(1),
                            lit!(key),
                            static_call!(
                                STROKE,
                                "getKeyStroke",
                                "(Ljava/lang/String;)Ljavax/swing/KeyStroke;"
                            ),
                            lit!(NAMES[command]),
                            call!(INPUT, "put", "(Ljavax/swing/KeyStroke;Ljava/lang/Object;)V"),
                        ]);
                    }
                    c.push(End);
                }
                pane!();
                c.extend([
                    I32Const(condition),
                    LocalGet(1),
                    static_call!(UTILITIES, UI_METHODS[2].0, UI_METHODS[2].1),
                ]);
            }
            if install {
                make!("javax/swing/plaf/ActionMapUIResource", 1);
                c.push(Drop);
                let action = l.allocate(class, spec::ACTIONS)?;
                for (i, key) in NAMES.into_iter().enumerate() {
                    c.extend([
                        l.new_object(action),
                        LocalTee(2),
                        lit!(key),
                        I32Const(i as i32),
                        ctor!(spec::ACTIONS, spec::COMMAND),
                        LocalGet(1),
                        lit!(key),
                        LocalGet(2),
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
                LocalGet(1),
                static_call!(UTILITIES, UI_METHODS[3].0, UI_METHODS[3].1),
            ]);
        }
        "<init>" => {
            let parent = l.classes.load(ACTION)?;
            c.extend([
                LocalGet(0),
                LocalGet(1),
                Call(
                    l.construct(
                        class,
                        &method(ACTION, k, "(Ljava/lang/String;)V"),
                        parent,
                        class,
                    )?
                    .context("tabbed pane action parent")?,
                ),
            ]);
            put!("command", "I", LocalGet(2));
        }
        "actionPerformed" => {
            locals.extend([
                PAYLOAD,
                PAYLOAD,
                ValType::I32,
                PAYLOAD,
                ValType::I32,
                ValType::I32,
            ]);
            let evt = "java/awt/event/ActionEvent";
            c.extend([
                LocalGet(1),
                call!(evt, "getSource", "()Ljava/lang/Object;"),
                LocalTee(2),
                call!(PANE, "getUI", READ_UI),
                LocalTee(3),
                RefTestNonNull(HeapType::Concrete(l.classes.load(BASIC)?)),
                I32Eqz,
                If(EMPTY),
                Return,
                End,
            ]);
            get!("command", "I");
            c.push(LocalSet(4));
            for (i, dir) in [12, 13, 3, 7, 1, 5, 7, 3].into_iter().enumerate() {
                c.extend([
                    LocalGet(4),
                    I32Const(i as i32),
                    I32Eq,
                    If(EMPTY),
                    LocalGet(3),
                    I32Const(dir),
                ]);
                if i >= 6 {
                    c.extend([
                        I32Const(if i == 6 { 1 } else { 5 }),
                        LocalGet(2),
                        call!(PANE, "getTabPlacement", "()I"),
                        I32Const(1),
                        I32And,
                        Select,
                    ]);
                }
                c.extend([call!(BASIC, "navigateSelectedTab", "(I)V"), Return, End]);
            }
            c.extend([
                LocalGet(4),
                I32Const(8),
                I32Eq,
                If(EMPTY),
                LocalGet(2),
                call!(AWT, "requestFocus", "()V"),
                Return,
                End,
                LocalGet(4),
                I32Const(9),
                I32Eq,
                If(EMPTY),
                LocalGet(3),
                call!(BASIC, "getVisibleComponent", "()Ljava/awt/Component;"),
                LocalTee(5),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(5),
                call!(AWT, "requestFocus", "()V"),
                End,
                Return,
                End,
            ]);
            c.extend([
                LocalGet(4),
                I32Const(10),
                I32Eq,
                If(EMPTY),
                LocalGet(1),
                call!(evt, "getActionCommand", TITLE),
                LocalTee(5),
                RefIsNull,
                If(EMPTY),
                Return,
                End,
                LocalGet(5),
                call!("java/lang/String", "length", "()I"),
                I32Eqz,
                If(EMPTY),
                Return,
                End,
                LocalGet(5),
                I32Const(0),
                call!("java/lang/String", "charAt", "(I)C"),
                static_call!("java/lang/Character", "toUpperCase", "(C)C"),
                LocalSet(6),
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(7),
                LocalGet(2),
                call!(PANE, "getTabCount", "()I"),
                I32GeS,
                BrIf(1),
                LocalGet(2),
                LocalGet(7),
                call!(PANE, "getMnemonicAt", "(I)I"),
                LocalGet(6),
                I32Eq,
                If(EMPTY),
                LocalGet(2),
                LocalGet(7),
                call!(PANE, "isEnabledAt", "(I)Z"),
                If(EMPTY),
                LocalGet(2),
                LocalGet(7),
                call!(PANE, "setSelectedIndex", "(I)V"),
                End,
                Return,
                End,
                LocalGet(7),
                I32Const(1),
                I32Add,
                LocalSet(7),
                Br(0),
                End,
                End,
                Return,
                End,
            ]);
            c.extend([
                LocalGet(4),
                I32Const(11),
                I32Eq,
                If(EMPTY),
                LocalGet(3),
                call!(BASIC, "getFocusIndex", "()I"),
                LocalTee(6),
                I32Const(0),
                I32GeS,
                If(EMPTY),
                LocalGet(2),
                LocalGet(6),
                call!(PANE, "setSelectedIndex", "(I)V"),
                End,
                Return,
                End,
            ]);
            c.extend([
                LocalGet(2),
                call!(PANE, "getTabLayoutPolicy", "()I"),
                If(EMPTY),
                LocalGet(2),
                call!(PANE, "getSelectedIndex", "()I"),
                I32Const(1),
                I32Const(-1),
                LocalGet(4),
                I32Const(12),
                I32Eq,
                Select,
                I32Add,
                LocalTee(6),
                LocalGet(2),
                call!(PANE, "getTabCount", "()I"),
                I32LtU,
                If(EMPTY),
                LocalGet(2),
                LocalGet(2),
                LocalGet(6),
                call!(PANE, "getBoundsAt", "(I)Ljava/awt/Rectangle;"),
                call!(COMPONENT, "scrollRectToVisible", "(Ljava/awt/Rectangle;)V"),
                End,
                End,
            ]);
        }
        _ => unreachable!(),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
