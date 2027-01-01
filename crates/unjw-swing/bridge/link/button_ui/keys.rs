use super::*;
use unjw_swing::api::{
    action::{ACTION, STROKE},
    button::BUTTON,
    component::RADIO,
    maps::{ACTION_MAP, INPUT, UI_METHODS},
};
const KEY: &str = "java/awt/event/KeyEvent";
const ENUM: &str = "java/util/Enumeration";
const STR_KEY: &str = "(Ljava/lang/String;)Ljavax/swing/KeyStroke;";
const ADD_KEY: &str = "(Ljavax/swing/KeyStroke;Ljava/lang/Object;)V";
const SET_ACTION: &str = "(Ljava/lang/Object;Ljavax/swing/Action;)V";
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let mut locals = vec![];
    let k = m.name.as_str();
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($t, $k, $d),
                    matches!($t, MODEL | ENUM | "java/util/Set"),
                )?
                .0,
            )
        };
    }
    macro_rules! stat {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($t, $k, $d), false)?)
        };
    }
    macro_rules! utility {
        ($i:expr) => {
            stat!(UTILITIES, UI_METHODS[$i].0, UI_METHODS[$i].1)
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! new{($ty:expr,$i:expr,$d:expr $(,$arg:expr)*)=>{{
    let ty=l.allocate(class,$ty)?;let init=l.construct(class,&method($ty,"<init>",$d),ty,ty)?.context("button map")?;
    c.extend([l.new_object(ty),LocalTee($i),$($arg,)*Call(init)]);
 }}}
    macro_rules! command {
        () => {
            field(
                class,
                read_slot(l, class, m, ui::ACTIONS, "command", "I")?,
                0,
                &mut c,
            )
        };
    }
    macro_rules! action {
        ($map:expr,$temp:expr,$name:expr,$i:expr) => {{
            new!(ui::ACTIONS, $temp, ui::INIT, lit!($name), I32Const($i));
            c.extend([
                LocalGet($map),
                lit!($name),
                LocalGet($temp),
                call!(ACTION_MAP, "put", SET_ACTION),
            ]);
        }};
    }
    macro_rules! traverse {
        () => {{
            c.extend([
                LocalGet(2),
                call!(B, "getModel", GET_MODEL),
                LocalTee(3),
                RefTestNonNull(HeapType::Concrete(l.classes.load(BUTTON)?)),
                If(E),
                LocalGet(3),
                call!(BUTTON, "getGroup", "()Ljavax/swing/ButtonGroup;"),
                LocalTee(4),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(4),
                call!(GROUP, "getElements", "()Ljava/util/Enumeration;"),
                LocalSet(4),
                Block(E),
                Loop(E),
                LocalGet(4),
                call!(ENUM, "hasMoreElements", "()Z"),
                I32Eqz,
                BrIf(1),
                LocalGet(4),
                call!(ENUM, "nextElement", SOURCE),
                LocalTee(5),
                RefTestNonNull(HeapType::Concrete(l.classes.load(SWITCH)?)),
                I32Eqz,
                BrIf(0),
                LocalGet(5),
                call!(AWT, "isVisible", "()Z"),
                I32Eqz,
                BrIf(0),
                LocalGet(5),
                call!(AWT, "isEnabled", "()Z"),
                I32Eqz,
                BrIf(0),
            ]);
        }};
    }
    match k {
        "<init>" if m.class == ui::ACTIONS => {
            let base = l.classes.load(ACTION)?;
            let init = l
                .construct(
                    class,
                    &method(ACTION, k, "(Ljava/lang/String;)V"),
                    base,
                    class,
                )?
                .context("button action")?;
            c.extend([
                LocalGet(0),
                LocalGet(1),
                Call(init),
                LocalGet(0),
                cast(class),
                LocalGet(2),
                store(class, slot(l, class, m, ui::ACTIONS, "command", "I")?),
            ]);
        }
        "<init>" | "keyTyped" | "keyReleased" => {}
        "accept" => c.extend([
            LocalGet(1),
            RefTestNonNull(HeapType::Concrete(l.classes.load(B)?)),
            If(E),
            LocalGet(1),
            call!(B, "getModel", GET_MODEL),
            call!(MODEL, "isEnabled", "()Z"),
            Return,
            End,
            I32Const(1),
        ]),
        "actionPerformed" => {
            // 2 source, 3 model, 4 elements, 5 current, 6 first, 7 previous, 8 next, 9 found, 10 direction, 11 last visible enabled button.
            locals.extend([
                PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, I, I, PAYLOAD,
            ]);
            c.extend([
                LocalGet(1),
                call!("java/awt/event/ActionEvent", "getSource", SOURCE),
                LocalSet(2),
            ]);
            command!();
            c.extend([
                LocalTee(10),
                I32Const(2),
                I32LtU,
                If(E),
                LocalGet(2),
                call!(B, "getModel", GET_MODEL),
                LocalSet(3),
                LocalGet(10),
                If(E),
                LocalGet(3),
                I32Const(0),
                call!(MODEL, "setPressed", "(Z)V"),
                LocalGet(3),
                I32Const(0),
                call!(MODEL, "setArmed", "(Z)V"),
                Else,
                LocalGet(3),
                I32Const(1),
                call!(MODEL, "setArmed", "(Z)V"),
                LocalGet(3),
                I32Const(1),
                call!(MODEL, "setPressed", "(Z)V"),
                LocalGet(2),
                call!(AWT, "hasFocus", "()Z"),
                I32Eqz,
                If(E),
                LocalGet(2),
                call!(JC, "requestFocus", "()V"),
                End,
                End,
                Return,
                End,
                LocalGet(2),
                RefTestNonNull(HeapType::Concrete(l.classes.load(SWITCH)?)),
                I32Eqz,
                If(E),
                Return,
                End,
            ]);
            traverse!();
            c.extend([
                LocalGet(5),
                LocalSet(11),
                LocalGet(6),
                RefIsNull,
                If(E),
                LocalGet(5),
                LocalSet(6),
                End,
                LocalGet(5),
                LocalGet(2),
                RefEq,
                If(E),
                I32Const(1),
                LocalSet(9),
                Else,
                LocalGet(9),
                If(E),
                LocalGet(8),
                RefIsNull,
                If(E),
                LocalGet(5),
                LocalSet(8),
                End,
                Else,
                LocalGet(5),
                LocalSet(7),
                End,
                End,
                Br(0),
                End,
                End,
                End,
                End,
                LocalGet(9),
                I32Eqz,
                If(E),
                Return,
                End,
                LocalGet(10),
                I32Const(3),
                I32Eq,
                If(E),
                LocalGet(8),
                RefIsNull,
                If(E),
                LocalGet(6),
                LocalSet(8),
                End,
                Else,
                LocalGet(7),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(7),
                LocalSet(8),
                Else,
                LocalGet(11),
                LocalSet(8),
                End,
                End,
                LocalGet(8),
                RefIsNull,
                LocalGet(2),
                LocalGet(8),
                RefEq,
                I32Or,
                If(E),
                Return,
                End,
                LocalGet(8),
                call!(B, "getModel", GET_MODEL),
                LocalSet(3),
            ]);
            for state in [1, 0] {
                c.extend([
                    LocalGet(8),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(RADIO)?)),
                    If(E),
                    LocalGet(3),
                    I32Const(state),
                    call!(MODEL, "setPressed", "(Z)V"),
                    LocalGet(3),
                    I32Const(state),
                    call!(MODEL, "setArmed", "(Z)V"),
                    End,
                ]);
                if state == 1 {
                    c.extend([
                        LocalGet(8),
                        call!(JC, "requestFocusInWindow", "()Z"),
                        Drop,
                        LocalGet(8),
                        I32Const(1),
                        call!(B, "setSelected", "(Z)V"),
                    ]);
                }
            }
        }
        "keyPressed" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, I]);
            c.extend([
                LocalGet(1),
                call!(KEY, "getSource", SOURCE),
                LocalTee(2),
                RefTestNonNull(HeapType::Concrete(l.classes.load(SWITCH)?)),
                I32Eqz,
                If(E),
                Return,
                End,
                LocalGet(1),
                stat!(
                    "java/awt/AWTKeyStroke",
                    "getAWTKeyStrokeForEvent",
                    "(Ljava/awt/event/KeyEvent;)Ljava/awt/AWTKeyStroke;"
                ),
                LocalSet(6),
            ]);
            for i in [0, 1] {
                c.extend([
                    LocalGet(2),
                    I32Const(i),
                    call!(AWT, "getFocusTraversalKeys", "(I)Ljava/util/Set;"),
                    LocalGet(6),
                    call!("java/util/Set", "contains", "(Ljava/lang/Object;)Z"),
                ]);
                if i == 0 {
                    c.push(LocalTee(7));
                }
            }
            c.extend([
                I32Or,
                I32Eqz,
                If(E),
                Return,
                End,
                LocalGet(1),
                call!(KEY, "consume", "()V"),
            ]);
            traverse!();
            c.extend([
                LocalGet(5),
                LocalSet(2),
                End,
                End,
                End,
                End,
                LocalGet(7),
                If(E),
                LocalGet(2),
                call!(AWT, "transferFocus", "()V"),
                Else,
                LocalGet(2),
                call!(AWT, "transferFocusBackward", "()V"),
                End,
            ]);
        }
        "toggleKeys" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(1),
                call!(JC, "getActionMap", "()Ljavax/swing/ActionMap;"),
                LocalSet(3),
                LocalGet(1),
                I32Const(1),
                call!(JC, "getInputMap", "(I)Ljavax/swing/InputMap;"),
                LocalSet(4),
                LocalGet(2),
                If(E),
            ]);
            new!(ui::KEYS, 5, "()V");
            c.extend([
                LocalGet(1),
                LocalGet(5),
                call!(AWT, "addKeyListener", "(Ljava/awt/event/KeyListener;)V"),
                LocalGet(1),
                I32Const(0),
                call!(AWT, "setFocusTraversalKeysEnabled", "(Z)V"),
            ]);
            action!(3, 5, "Previous", 2);
            action!(3, 5, "Next", 3);
            c.push(Else);
            for name in ["Previous", "Next"] {
                c.extend([
                    LocalGet(3),
                    lit!(name),
                    call!(ACTION_MAP, "remove", "(Ljava/lang/Object;)V"),
                ]);
            }
            c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(
                    UI,
                    "getToggleHandler",
                    "(Ljavax/swing/AbstractButton;)Ljava/awt/event/KeyListener;"
                ),
                LocalTee(5),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(1),
                LocalGet(5),
                call!(AWT, "removeKeyListener", "(Ljava/awt/event/KeyListener;)V"),
                End,
                End,
            ]);
            for (stroke, name) in [
                ("UP", "Previous"),
                ("LEFT", "Previous"),
                ("DOWN", "Next"),
                ("RIGHT", "Next"),
            ] {
                c.extend([
                    LocalGet(4),
                    lit!(stroke),
                    stat!(STROKE, "getKeyStroke", STR_KEY),
                    LocalGet(2),
                    If(BlockType::Result(PAYLOAD)),
                    lit!(name),
                    Else,
                    RefNull(NULL_REF),
                    End,
                    call!(INPUT, "put", ADD_KEY),
                ]);
            }
        }
        "installKeyboardActions" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(HANDLER, "updateMnemonicBinding", BUTTON_ARG),
            ]);
            new!("javax/swing/plaf/ActionMapUIResource", 2, "()V");
            action!(2, 3, "pressed", 0);
            action!(2, 3, "released", 1);
            c.extend([
                LocalGet(1),
                LocalGet(2),
                utility!(3),
                LocalGet(1),
                call!(B, "getUI", "()Ljavax/swing/plaf/ButtonUI;"),
                LocalTee(2),
                RefTestNonNull(HeapType::Concrete(l.classes.load(UI)?)),
                If(E),
                LocalGet(2),
                call!(UI, "getPropertyPrefix", ui::PREFIX),
                lit!("focusInputMap"),
                call!(STR, "concat", "(Ljava/lang/String;)Ljava/lang/String;"),
                stat!(MANAGER, "get", GET),
                LocalSet(3),
                Else,
                RefNull(NULL_REF),
                LocalSet(3),
                End,
                LocalGet(3),
                RefIsNull,
                If(E),
            ]);
            new!("javax/swing/plaf/InputMapUIResource", 3, "()V");
            for (name, stroke) in [("pressed", "SPACE"), ("released", "released SPACE")] {
                c.extend([
                    LocalGet(3),
                    lit!(stroke),
                    stat!(STROKE, "getKeyStroke", STR_KEY),
                    lit!(name),
                    call!(INPUT, "put", ADD_KEY),
                ]);
            }
            c.extend([End, LocalGet(1), I32Const(0), LocalGet(3), utility!(2)]);
        }
        "uninstallKeyboardActions" => c.extend([
            LocalGet(1),
            I32Const(2),
            RefNull(NULL_REF),
            utility!(2),
            LocalGet(1),
            I32Const(0),
            RefNull(NULL_REF),
            utility!(2),
            LocalGet(1),
            RefNull(NULL_REF),
            utility!(3),
        ]),
        "updateMnemonicBinding" => {
            locals.extend([PAYLOAD, I]);
            c.extend([
                LocalGet(1),
                I32Const(2),
                utility!(0),
                LocalSet(2),
                LocalGet(1),
                call!(B, "getMnemonic", "()I"),
                LocalTee(3),
                If(E),
                LocalGet(2),
                RefIsNull,
                If(E),
            ]);
            new!(
                "javax/swing/plaf/ComponentInputMapUIResource",
                2,
                ui::UI_ARG,
                LocalGet(1)
            );
            c.extend([
                LocalGet(1),
                I32Const(2),
                LocalGet(2),
                utility!(2),
                End,
                LocalGet(2),
                call!(INPUT, "clear", "()V"),
            ]);
            for (mask, release) in [(8, 0), (40, 0), (8, 1), (40, 1), (0, 1)] {
                c.extend([
                    LocalGet(2),
                    LocalGet(3),
                    I32Const(mask),
                    I32Const(release),
                    stat!(STROKE, "getKeyStroke", "(IIZ)Ljavax/swing/KeyStroke;"),
                    lit!((if release == 1 { "released" } else { "pressed" })),
                    call!(INPUT, "put", ADD_KEY),
                ]);
            }
            c.extend([
                Else,
                LocalGet(2),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(2),
                call!(INPUT, "clear", "()V"),
                End,
                End,
            ]);
        }
        _ => bail!("unknown button keyboard method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
