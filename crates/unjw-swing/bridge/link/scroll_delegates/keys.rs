use super::*;
use unjw_swing::api::{
    UTILITIES,
    action::{ACTION, STROKE},
    maps::{ACTION_MAP, INPUT, UI_METHODS},
};
const BINDINGS: [(&str, &str); 10] = [
    ("UP", "unitScrollUp"),
    ("DOWN", "unitScrollDown"),
    ("PAGE_UP", "scrollUp"),
    ("PAGE_DOWN", "scrollDown"),
    ("LEFT", "unitScrollLeft"),
    ("RIGHT", "unitScrollRight"),
    ("ctrl PAGE_UP", "scrollLeft"),
    ("ctrl PAGE_DOWN", "scrollRight"),
    ("ctrl HOME", "scrollHome"),
    ("ctrl END", "scrollEnd"),
];
const SCROLLABLE: &str = "javax/swing/Scrollable";
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let mut locals = vec![];
    macro_rules! call {
        ($t:expr,$key:expr,$d:expr) => {
            Call(
                l.virtual_call(class, &method($t, $key, $d), $t == SCROLLABLE)?
                    .0,
            )
        };
    }
    macro_rules! stat {
        ($t:expr,$key:expr,$d:expr) => {
            Call(l.call(class, &method($t, $key, $d), false)?)
        };
    }
    macro_rules! lit {
        ($key:expr) => {
            Call(l.string_literal(&$key.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    match m.name.as_str() {
        "<init>" => {
            let parent = l.classes.load(ACTION)?;
            c.extend([
                LocalGet(0),
                LocalGet(1),
                Call(
                    l.construct(
                        class,
                        &method(ACTION, "<init>", "(Ljava/lang/String;)V"),
                        parent,
                        class,
                    )?
                    .context("pane action")?,
                ),
                LocalGet(0),
                cast(class),
                LocalGet(2),
                store(class, slot(l, class, m, a::ACTION, "operation", "I")?),
            ]);
        }
        "installKeyboardActions" | "uninstallKeyboardActions" => {
            locals.extend([PAYLOAD; 3]);
            if m.name == "installKeyboardActions" {
                for (i, t) in [
                    (2, "javax/swing/plaf/InputMapUIResource"),
                    (3, "javax/swing/plaf/ActionMapUIResource"),
                ] {
                    let id = l.allocate(class, t)?;
                    c.extend([
                        l.new_object(id),
                        LocalTee(i),
                        Call(
                            l.construct(class, &method(t, "<init>", "()V"), id, id)?
                                .context("pane keyboard map")?,
                        ),
                    ]);
                }
                let id = l.allocate(class, a::ACTION)?;
                for (i, (stroke, key)) in BINDINGS.into_iter().enumerate() {
                    c.extend([
                        l.new_object(id),
                        LocalTee(4),
                        lit!(key),
                        I32Const(i as i32),
                        Call(
                            l.construct(
                                class,
                                &method(a::ACTION, "<init>", "(Ljava/lang/String;I)V"),
                                id,
                                id,
                            )?
                            .context("scroll pane key")?,
                        ),
                        LocalGet(3),
                        lit!(key),
                        LocalGet(4),
                        call!(
                            ACTION_MAP,
                            "put",
                            "(Ljava/lang/Object;Ljavax/swing/Action;)V"
                        ),
                        LocalGet(2),
                        lit!(stroke),
                        stat!(
                            STROKE,
                            "getKeyStroke",
                            "(Ljava/lang/String;)Ljavax/swing/KeyStroke;"
                        ),
                        lit!(key),
                        call!(INPUT, "put", "(Ljavax/swing/KeyStroke;Ljava/lang/Object;)V"),
                    ]);
                }
            }
            c.extend([
                LocalGet(1),
                I32Const(1),
                LocalGet(2),
                stat!(UTILITIES, UI_METHODS[2].0, UI_METHODS[2].1),
                LocalGet(1),
                LocalGet(3),
                stat!(UTILITIES, UI_METHODS[3].0, UI_METHODS[3].1),
            ]);
        }
        _ => {
            // 2 pane, 3 viewport, 4 view, 5 visible bounds, 6 position, 7 action,
            // 8 left-to-right, 9 increment, 10 limit, 11 coordinate, 12 sign.
            locals.extend([PAYLOAD; 5]);
            locals.extend([I; 6]);
            let r = l.classes.load(RECT)?;
            let pt = l.classes.load("java/awt/Point")?;
            macro_rules! rect {
                ($key:expr) => {
                    field(r, read_slot(l, class, m, RECT, $key, "I")?, 5, &mut c)
                };
            }
            c.extend([
                LocalGet(1),
                call!("java/util/EventObject", "getSource", "()Ljava/lang/Object;"),
                LocalTee(2),
                call!(s::PANE, "getViewport", s::GET_VIEWPORT),
                LocalTee(3),
                RefIsNull,
                If(E),
                Return,
                End,
                LocalGet(3),
                call!(v::VIEW, "getView", v::GET_VIEW),
                LocalTee(4),
                RefIsNull,
                If(E),
                Return,
                End,
                LocalGet(3),
                call!(v::VIEW, "getViewRect", v::GET_RECT),
                LocalSet(5),
                LocalGet(3),
                call!(v::VIEW, "getViewPosition", v::GET_POINT),
                LocalSet(6),
            ]);
            field(
                class,
                read_slot(l, class, m, a::ACTION, "operation", "I")?,
                0,
                &mut c,
            );
            c.extend([
                LocalSet(7),
                LocalGet(2),
                call!(
                    AWT,
                    "getComponentOrientation",
                    "()Ljava/awt/ComponentOrientation;"
                ),
                call!("java/awt/ComponentOrientation", "isLeftToRight", "()Z"),
                LocalSet(8),
                I32Const(1),
                I32Const(-1),
                LocalGet(7),
                I32Const(1),
                I32And,
                Select,
                LocalSet(12),
            ]);
            for (x, key, len, op) in [
                (true, "x", "width", "getWidth"),
                (false, "y", "height", "getHeight"),
            ] {
                c.extend([LocalGet(4), call!(AWT, op, "()I")]);
                rect!(len);
                c.extend([
                    I32Sub,
                    LocalSet(10),
                    LocalGet(7),
                    I32Const(8),
                    I32GeS,
                    If(E),
                    LocalGet(10),
                    I32Const(0),
                    LocalGet(7),
                    I32Const(9),
                    I32Eq,
                ]);
                if x {
                    c.extend([LocalGet(8), I32Eqz, I32Xor]);
                }
                c.extend([
                    Select,
                    LocalSet(11),
                    Else,
                    LocalGet(7),
                    I32Const(4),
                    if x { I32GeS } else { I32LtS },
                    If(E),
                    LocalGet(4),
                ]);
                let scroll = l.classes.load(SCROLLABLE)?;
                l.type_test(scroll, &mut c);
                c.extend([If(INT), LocalGet(7), I32Const(2), I32And, If(INT)]);
                for method_name in ["getScrollableBlockIncrement", "getScrollableUnitIncrement"] {
                    if method_name.contains("Unit") {
                        c.push(Else);
                    }
                    c.extend([
                        LocalGet(4),
                        LocalGet(5),
                        I32Const(i32::from(!x)),
                        LocalGet(12),
                    ]);
                    if x {
                        c.extend([I32Const(1), I32Const(-1), LocalGet(8), Select, I32Mul]);
                    }
                    c.push(call!(SCROLLABLE, method_name, "(Ljava/awt/Rectangle;II)I"));
                }
                c.extend([End, Else]);
                rect!(len);
                c.extend([
                    I32Const(10),
                    LocalGet(7),
                    I32Const(2),
                    I32And,
                    Select,
                    End,
                    LocalSet(9),
                ]);
                rect!(key);
                c.extend([
                    LocalGet(9),
                    LocalGet(12),
                    I32Mul,
                    I32Add,
                    LocalTee(11),
                    LocalGet(10),
                    LocalGet(11),
                    LocalGet(10),
                    I32LtS,
                    Select,
                    LocalTee(11),
                    I32Const(0),
                    LocalGet(11),
                    I32Const(0),
                    I32GtS,
                    Select,
                    LocalSet(11),
                ]);
                if x {
                    c.extend([
                        LocalGet(8),
                        I32Eqz,
                        LocalGet(10),
                        I32Const(0),
                        I32LtS,
                        I32And,
                        If(E),
                        LocalGet(10),
                        LocalSet(11),
                        End,
                    ]);
                }
                c.push(Else);
                rect!(key);
                c.extend([
                    LocalSet(11),
                    End,
                    End,
                    LocalGet(6),
                    cast(pt),
                    LocalGet(11),
                    store(pt, slot(l, class, m, "java/awt/Point", key, "I")?),
                ]);
            }
            c.extend([
                LocalGet(3),
                LocalGet(6),
                call!(v::VIEW, "setViewPosition", v::SET_POINT),
            ]);
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
