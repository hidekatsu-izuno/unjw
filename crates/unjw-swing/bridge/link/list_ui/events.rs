//! Listener wiring. The native selection engine reads the live list and
//! forwards mutations through JList so custom selection models are honored.
use super::*;
use unjw_swing::{
    api::{
        UTILITIES,
        action::STROKE,
        jlist::{
            BASIC, BIAS, HANDLER, HANDLER_TYPE, LTYPE,
            input::{
                APPLY,
                events::{FOCUS, LISTENERS, MOUSE, OWNER},
            },
        },
        laf,
        maps::INPUT,
    },
    choice::input::{self as policy, Op},
};
const ME: &str = "java/awt/event/MouseEvent";
const KE: &str = "java/awt/event/KeyEvent";
const IE: &str = "java/awt/event/InputEvent";
const TEXT: &str = "Ljava/lang/String;";
const STRING: &str = "java/lang/String";
const INT: ValType = ValType::I32;
const ELEMENT: &str = "javax/swing/ListCellRenderer";
pub(in super::super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    let owner = m.class.as_str();
    let k = m.name.as_str();
    if k != "eventState" {
        nonnull(0, l, &mut c);
    }
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($t, $k, $d),
                    matches!($t, MODEL_API | ELEMENT),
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
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! op {
        ($a:ident) => {
            c.extend([LocalGet(2), I32Const(Op::$a as i32), I32Eq, If(EMPTY)])
        };
    }
    macro_rules! get {
        ($t:expr,$idx:expr,$k:expr,$d:expr) => {
            field(
                l.classes.load($t)?,
                read_slot(l, class, m, $t, $k, $d)?,
                $idx,
                &mut c,
            )
        };
    }
    macro_rules! put {
        ($t:expr,$idx:expr,$k:expr,$d:expr,$v:expr) => {{
            let ty = l.classes.load($t)?;
            c.extend([
                LocalGet($idx),
                cast(ty),
                $v,
                store(ty, slot(l, class, m, $t, $k, $d)?),
            ]);
        }};
    }
    macro_rules! list {
        ($i:expr) => {{
            if owner == HANDLER {
                get!(HANDLER, 0, "list", LTYPE);
            } else {
                get!(owner, 0, "this$0", OWNER);
                c.push(LocalSet($i));
                get!(BASIC, $i, "list", LTYPE);
            }
            c.extend([LocalTee($i), RefIsNull, If(EMPTY), Return, End]);
        }};
    }
    match k {
        "installListeners" | "uninstallListeners" => {
            let add = k == "installListeners";
            c.extend([
                LocalGet(0),
                Call(
                    l.special_call(
                        class,
                        &method(
                            BASIC,
                            if add {
                                "installModelListeners"
                            } else {
                                "uninstallModelListeners"
                            },
                            "()V",
                        ),
                        false,
                    )?
                    .0,
                ),
            ]);
            locals.extend([PAYLOAD, PAYLOAD]);
            get!(BASIC, 0, "list", LTYPE);
            c.push(LocalSet(1));
            if add {
                for (field, ty, method_name) in LISTENERS {
                    c.extend([
                        LocalGet(0),
                        call!(BASIC, method_name, &format!("(){ty}")),
                        LocalSet(2),
                    ]);
                    put!(BASIC, 0, field, ty, LocalGet(2));
                }
            }
            for (name, field, ty) in [
                ("Focus", "focusListener", LISTENERS[0].1),
                ("Mouse", "mouseInputListener", LISTENERS[1].1),
                ("MouseMotion", "mouseInputListener", LISTENERS[1].1),
                ("Key", "handler", HANDLER_TYPE),
            ] {
                get!(BASIC, 0, field, ty);
                c.extend([
                    LocalTee(2),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(1),
                    LocalGet(2),
                    call!(
                        AWT,
                        &format!("{}{name}Listener", if add { "add" } else { "remove" }),
                        &format!("(Ljava/awt/event/{name}Listener;)V")
                    ),
                    End,
                ]);
            }
            if !add {
                for (field, ty, _) in LISTENERS {
                    put!(BASIC, 0, field, ty, RefNull(NULL_REF));
                }
            }
        }
        "createFocusListener" | "createMouseInputListener" => {
            get!(BASIC, 0, "handler", HANDLER_TYPE)
        }
        "<init>" if matches!(owner, MOUSE | FOCUS) => {
            nonnull(1, l, &mut c);
            put!(owner, 0, "this$0", OWNER, LocalGet(1));
        }
        "mouseClicked" | "mouseEntered" | "mouseExited" | "mouseMoved" | "keyReleased" => {}
        "mousePressed" | "mouseReleased" | "mouseDragged" | "keyTyped" | "keyPressed" => {
            locals.push(PAYLOAD);
            list!(2);
            let id = match k {
                "mousePressed" => policy::PRESS,
                "mouseReleased" => policy::RELEASE,
                "mouseDragged" => policy::DRAG,
                "keyTyped" => policy::TYPED,
                _ => policy::KEY_DOWN,
            };
            c.extend([
                LocalGet(2),
                LocalGet(1),
                I32Const(id),
                RefFunc(l.call(class, &method(BASIC, "applyInput", APPLY), false)?),
                Call(l.import(Import::SwingListInput)),
            ]);
        }
        "focusGained" | "focusLost" | "repaintCellFocus" => {
            let i = if k == "repaintCellFocus" { 1 } else { 2 };
            locals.extend([PAYLOAD, INT, PAYLOAD]);
            list!(i);
            c.extend([
                LocalGet(i),
                call!(WIDGET, "getLeadSelectionIndex", "()I"),
                LocalTee(i + 1),
                LocalGet(i),
                call!(WIDGET, "getModel", READ_MODEL),
                call!(MODEL_API, "getSize", "()I"),
                I32LtU,
                If(EMPTY),
                LocalGet(i),
                LocalGet(i + 1),
                LocalGet(i + 1),
                call!(WIDGET, "getCellBounds", "(II)Ljava/awt/Rectangle;"),
                LocalTee(i + 2),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(i),
                LocalGet(i + 2),
                call!(COMPONENT, "repaint", "(Ljava/awt/Rectangle;)V"),
                End,
                End,
            ]);
        }
        "eventState" => {
            // list, event, operation, two integer arguments
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, INT, INT, ValType::I64]);
            op!(MouseOK);
            c.extend([
                LocalGet(0),
                call!(AWT, "isEnabled", "()Z"),
                LocalGet(1),
                stat!(
                    UTILITIES,
                    "isLeftMouseButton",
                    "(Ljava/awt/event/MouseEvent;)Z"
                ),
                I32And,
                LocalGet(1),
                call!(IE, "isConsumed", "()Z"),
                I32Eqz,
                I32And,
                Return,
                End,
            ]);
            op!(Focus);
            c.extend([
                LocalGet(0),
                call!(AWT, "hasFocus", "()Z"),
                I32Eqz,
                LocalGet(0),
                call!(COMPONENT, "isRequestFocusEnabled", "()Z"),
                I32And,
                If(EMPTY),
                LocalGet(0),
                call!(AWT, "requestFocus", "()V"),
                End,
                I32Const(0),
                Return,
                End,
            ]);
            op!(DragEnabled);
            c.extend([
                LocalGet(0),
                call!(WIDGET, "getDragEnabled", "()Z"),
                Return,
                End,
            ]);
            op!(Shift);
            c.extend([LocalGet(1), call!(IE, "isShiftDown", "()Z"), Return, End]);
            op!(Alt);
            c.extend([LocalGet(1), call!(IE, "isAltDown", "()Z"), Return, End]);
            op!(Shortcut);
            c.extend([
                LocalGet(1),
                call!(IE, "getModifiersEx", "()I"),
                stat!(
                    "java/awt/Toolkit",
                    "getDefaultToolkit",
                    "()Ljava/awt/Toolkit;"
                ),
                call!("java/awt/Toolkit", "getMenuShortcutKeyMaskEx", "()I"),
                I32And,
                Return,
                End,
            ]);
            op!(File);
            c.extend([
                I32Const(1),
                stat!("java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;"),
                LocalGet(0),
                lit!("List.isFileList"),
                call!(
                    COMPONENT,
                    "getClientProperty",
                    "(Ljava/lang/Object;)Ljava/lang/Object;"
                ),
                call!("java/lang/Boolean", "equals", "(Ljava/lang/Object;)Z"),
                Return,
                End,
            ]);
            op!(Hit);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(ME, "getPoint", "()Ljava/awt/Point;"),
                LocalTee(5),
                call!(WIDGET, "locationToIndex", "(Ljava/awt/Point;)I"),
                LocalTee(8),
                I32Const(0),
                I32GeS,
                LocalGet(3),
                I32And,
                If(EMPTY),
            ]);
            c.extend([
                LocalGet(0),
                call!(
                    WIDGET,
                    "getCellRenderer",
                    "()Ljavax/swing/ListCellRenderer;"
                ),
                LocalGet(0),
                LocalGet(0),
                call!(WIDGET, "getModel", READ_MODEL),
                LocalGet(8),
                call!(MODEL_API, "getElementAt", "(I)Ljava/lang/Object;"),
                LocalGet(8),
                I32Const(0),
                I32Const(0),
                call!(ELEMENT, "getListCellRendererComponent", RENDER),
                LocalTee(6),
                call!(AWT, "getPreferredSize", "()Ljava/awt/Dimension;"),
                LocalSet(7),
            ]);
            get!(DIM, 7, "width", "I");
            c.push(LocalSet(9));
            c.extend([
                LocalGet(0),
                LocalGet(8),
                LocalGet(8),
                call!(WIDGET, "getCellBounds", "(II)Ljava/awt/Rectangle;"),
                LocalSet(7),
                LocalGet(6),
                call!(
                    AWT,
                    "getComponentOrientation",
                    "()Ljava/awt/ComponentOrientation;"
                ),
                call!("java/awt/ComponentOrientation", "isLeftToRight", "()Z"),
                I32Eqz,
                If(EMPTY),
                LocalGet(7),
                cast(l.classes.load(RECT)?),
            ]);
            get!(RECT, 7, "x", "I");
            get!(RECT, 7, "width", "I");
            c.extend([
                I32Add,
                LocalGet(9),
                I32Sub,
                store(l.classes.load(RECT)?, slot(l, class, m, RECT, "x", "I")?),
                End,
            ]);
            put!(RECT, 7, "width", "I", LocalGet(9));
            c.extend([
                LocalGet(7),
                LocalGet(5),
                call!(RECT, "contains", "(Ljava/awt/Point;)Z"),
                I32Eqz,
                If(EMPTY),
                I32Const(-1),
                Return,
                End,
                End,
                LocalGet(8),
                Return,
                End,
            ]);
            op!(Navigation);
            c.extend([
                LocalGet(0),
                I32Const(1),
                call!(COMPONENT, "getInputMap", "(I)Ljavax/swing/InputMap;"),
                LocalTee(5),
                RefIsNull,
                If(EMPTY),
                I32Const(0),
                Return,
                End,
                LocalGet(5),
                LocalGet(1),
                stat!(
                    STROKE,
                    "getKeyStrokeForEvent",
                    "(Ljava/awt/event/KeyEvent;)Ljavax/swing/KeyStroke;"
                ),
                call!(INPUT, "get", "(Ljavax/swing/KeyStroke;)Ljava/lang/Object;"),
                RefIsNull,
                I32Eqz,
                Return,
                End,
            ]);
            c.extend([
                LocalGet(0),
                call!(WIDGET, "getUI", jl::READ_UI),
                LocalSet(5),
            ]);
            get!(BASIC, 5, "handler", HANDLER_TYPE);
            c.push(LocalSet(5));
            op!(Reset);
            put!(HANDLER, 5, "lastTime", "J", I64Const(0));
            for field in ["typedString", "prefix"] {
                put!(HANDLER, 5, field, TEXT, lit!(""));
            }
            c.extend([I32Const(0), Return, End]);
            op!(Prefix);
            c.extend([
                LocalGet(1),
                call!(KE, "getKeyChar", "()C"),
                LocalTee(8),
                stat!(STRING, "valueOf", "(C)Ljava/lang/String;"),
                LocalSet(6),
                LocalGet(1),
                call!(IE, "getWhen", "()J"),
                LocalTee(10),
            ]);
            get!(HANDLER, 5, "lastTime", "J");
            c.extend([
                I64Sub,
                lit!("List.timeFactor"),
                stat!(
                    laf::MANAGER,
                    "get",
                    "(Ljava/lang/Object;)Ljava/lang/Object;"
                ),
                LocalTee(7),
                RefIsNull,
                If(BlockType::Result(ValType::I64)),
                I64Const(1000),
                Else,
                LocalGet(7),
                call!("java/lang/Long", "longValue", "()J"),
                End,
                I64LtS,
                LocalSet(9),
            ]);
            put!(HANDLER, 5, "lastTime", "J", LocalGet(10));
            get!(HANDLER, 5, "typedString", TEXT);
            c.extend([
                LocalTee(7),
                RefIsNull,
                I32Eqz,
                LocalGet(9),
                I32And,
                If(EMPTY),
                LocalGet(7),
                LocalGet(6),
                call!(STRING, "concat", "(Ljava/lang/String;)Ljava/lang/String;"),
                LocalSet(6),
            ]);
            put!(HANDLER, 5, "typedString", TEXT, LocalGet(6));
            get!(HANDLER, 5, "prefix", TEXT);
            c.extend([
                LocalTee(7),
                call!(STRING, "length", "()I"),
                I32Const(1),
                I32Eq,
                If(EMPTY),
                LocalGet(7),
                I32Const(0),
                call!(STRING, "charAt", "(I)C"),
                LocalGet(8),
                I32Eq,
                If(EMPTY),
                I32Const(1),
                Return,
                End,
                End,
                Else,
            ]);
            put!(HANDLER, 5, "typedString", TEXT, LocalGet(6));
            c.push(End);
            put!(HANDLER, 5, "prefix", TEXT, LocalGet(6));
            c.extend([LocalGet(9), I32Eqz, Return, End]);
            op!(Search);
            let bias = l.classes.load(BIAS)?;
            let forward = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: BIAS.into(),
                        name: "Forward".into(),
                        descriptor: "Ljavax/swing/text/Position$Bias;".into(),
                    },
                    true,
                    false,
                )?
                .index;
            c.extend([Call(l.initialize(bias)), LocalGet(0)]);
            get!(HANDLER, 5, "prefix", TEXT);
            c.extend([
                LocalGet(3),
                GlobalGet(forward),
                call!(
                    WIDGET,
                    "getNextMatch",
                    "(Ljava/lang/String;ILjavax/swing/text/Position$Bias;)I"
                ),
                Return,
                End,
                I32Const(0),
            ]);
        }
        _ => bail!("unknown list UI event {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
