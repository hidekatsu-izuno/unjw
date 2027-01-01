//! DefaultCaret selection tags, text UI coordinate mapping and cursor drawing.
use super::*;
use unjw_swing::api::{caret::visual::*, highlighter as hl};
const RECT: &str = "java/awt/Rectangle";
const MOUSE: &str = "java/awt/event/MouseEvent";
const G: &str = "java/awt/Graphics";
const OBJ: &str = "Ljava/lang/Object;";
const MAP: &str =
    "(Ljavax/swing/text/JTextComponent;ILjavax/swing/text/Position$Bias;)Ljava/awt/Rectangle;";
const HIT: &str =
    "(Ljavax/swing/text/JTextComponent;Ljava/awt/Point;[Ljavax/swing/text/Position$Bias;)I";
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let key = m.name.as_str();
    let mut locals = vec![];
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(class, &method($o, $k, $d), $o == hl::CONTRACT)?
                    .0,
            )
        };
    }
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, DEFAULT, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($k:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, DEFAULT, $k, $d)?),
            ])
        };
    }
    macro_rules! component {
        () => {
            get!("component", EDITOR)
        };
    }
    macro_rules! ui {
        () => {{
            component!();
            c.extend([
                call!(TEXT, "getUI", hl::GET_TEXT_UI),
                LocalTee(2),
                RefIsNull,
                If(E),
                Return,
                End,
                LocalGet(2),
            ]);
            component!();
        }};
    }
    macro_rules! rect {
        ($i:expr,$k:expr) => {
            field(
                l.classes.load(RECT)?,
                read_slot(l, class, m, RECT, $k, "I")?,
                $i,
                &mut c,
            )
        };
    }
    match key {
        "getSelectionPainter" => {
            let id = l.classes.load(hl::DEFAULT)?;
            let f = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: hl::DEFAULT.into(),
                        name: "DefaultPainter".into(),
                        descriptor: hl::DEFAULT_TYPE.into(),
                    },
                    true,
                    false,
                )?
                .index;
            c.extend([Call(l.initialize(id)), GlobalGet(f)]);
        }
        "refreshSelection" => {
            locals.extend([PAYLOAD, PAYLOAD, I, I]);
            component!();
            c.extend([RefIsNull, If(E), Return, End]);
            component!();
            c.extend([
                call!(TEXT, "getHighlighter", hl::GET),
                LocalTee(1),
                RefIsNull,
                If(E),
                Return,
                End,
            ]);
            get!("selectionTag", OBJ);
            c.push(LocalSet(2));
            get!("selectionVisible", "Z");
            get!("dot", "I");
            get!("mark", "I");
            c.extend([I32Ne, I32And, If(E)]);
            for (i, method_name) in [(3, "min"), (4, "max")] {
                get!("dot", "I");
                get!("mark", "I");
                c.extend([
                    Call(l.call(
                        class,
                        &method("java/lang/Math", method_name, "(II)I"),
                        false,
                    )?),
                    LocalSet(i),
                ]);
            }
            c.extend([
                LocalGet(2),
                RefIsNull,
                If(E),
                LocalGet(1),
                LocalGet(3),
                LocalGet(4),
                LocalGet(0),
                call!(DEFAULT, "getSelectionPainter", SELECT_PAINTER),
                call!(
                    hl::CONTRACT,
                    "addHighlight",
                    "(IILjavax/swing/text/Highlighter$HighlightPainter;)Ljava/lang/Object;"
                ),
                LocalSet(2),
            ]);
            put!("selectionTag", OBJ, LocalGet(2));
            c.extend([
                Else,
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                LocalGet(4),
                call!(hl::CONTRACT, "changeHighlight", "(Ljava/lang/Object;II)V"),
                End,
                Else,
                LocalGet(2),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(1),
                LocalGet(2),
                call!(hl::CONTRACT, "removeHighlight", "(Ljava/lang/Object;)V"),
            ]);
            put!("selectionTag", OBJ, RefNull(NULL_REF));
            c.extend([End, End]);
        }
        "positionCaret" | "moveCaret" => {
            locals.extend([PAYLOAD, PAYLOAD, I, PAYLOAD]);
            let bias = l.classes.load("[Ljavax/swing/text/Position$Bias;")?;
            ui!();
            c.extend([
                LocalGet(1),
                call!(MOUSE, "getPoint", "()Ljava/awt/Point;"),
                I32Const(1),
                l.new_array(bias),
                LocalTee(3),
                call!(TEXT_DELEGATE, "viewToModel", HIT),
                LocalTee(4),
                I32Const(0),
                I32GeS,
                If(E),
                LocalGet(3),
                cast(bias),
                I32Const(0),
                ArrayGet(bias),
                LocalTee(5),
                RefIsNull,
                If(E),
                LocalGet(0),
                LocalGet(4),
            ]);
            let move_key = if key == "moveCaret" {
                "moveDot"
            } else {
                "setDot"
            };
            c.extend([
                call!(DEFAULT, move_key, "(I)V"),
                Else,
                LocalGet(0),
                LocalGet(4),
                LocalGet(5),
                call!(DEFAULT, move_key, STEP),
                End,
                End,
            ]);
        }
        "mousePressed" | "mouseReleased" | "mouseDragged" => {
            c.extend([
                LocalGet(1),
                Call(l.call(
                    class,
                    &method(
                        UTILITIES,
                        "isLeftMouseButton",
                        "(Ljava/awt/event/MouseEvent;)Z",
                    ),
                    false,
                )?),
                I32Eqz,
                If(E),
                Return,
                End,
            ]);
            if key == "mousePressed" {
                c.extend([LocalGet(1), call!(MOUSE, "isConsumed", "()Z"), If(E)]);
                put!("shouldHandleRelease", "Z", I32Const(1));
                c.extend([Return, End]);
                put!("shouldHandleRelease", "Z", I32Const(0));
            } else {
                if key == "mouseReleased" {
                    get!("shouldHandleRelease", "Z");
                    c.extend([I32Eqz, If(E), Return, End]);
                }
                c.extend([
                    LocalGet(1),
                    call!(MOUSE, "isConsumed", "()Z"),
                    If(E),
                    Return,
                    End,
                ]);
            }
            if key == "mouseDragged" {
                component!();
                c.extend([
                    call!(TEXT, "isEnabled", "()Z"),
                    If(E),
                    LocalGet(0),
                    LocalGet(1),
                    call!(DEFAULT, "moveCaret", MOUSE_ARG),
                    End,
                ]);
            } else {
                c.extend([
                    LocalGet(1),
                    call!(MOUSE, "getModifiersEx", "()I"),
                    I32Const(64),
                    I32And,
                    If(E),
                    LocalGet(0),
                    LocalGet(1),
                    call!(DEFAULT, "moveCaret", MOUSE_ARG),
                    Else,
                    LocalGet(1),
                    call!(MOUSE, "isPopupTrigger", "()Z"),
                    I32Eqz,
                    If(E),
                    LocalGet(0),
                    LocalGet(1),
                    call!(DEFAULT, "positionCaret", MOUSE_ARG),
                    End,
                    End,
                ]);
            }
        }
        "damage" => {
            c.extend([LocalGet(1), RefIsNull, If(E), Return, End, LocalGet(0)]);
            rect!(1, "x");
            c.extend([I32Const(4), I32Sub]);
            rect!(1, "y");
            c.push(I32Const(10));
            rect!(1, "height");
            c.extend([
                call!(RECT, "setBounds", "(IIII)V"),
                LocalGet(0),
                call!(DEFAULT, "repaint", "()V"),
            ]);
        }
        "adjustVisibility" | "repaint" => {
            component!();
            c.extend([RefIsNull, If(E), Return, End]);
            component!();
            if key == "adjustVisibility" {
                c.extend([LocalGet(1), call!(TEXT, "scrollRectToVisible", RECT_ARG)]);
            } else {
                for k in ["x", "y", "width", "height"] {
                    rect!(0, k);
                }
                c.push(call!(TEXT, "repaint", "(IIII)V"));
            }
        }
        "paint" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(0),
                call!(DEFAULT, "isVisible", "()Z"),
                I32Eqz,
                If(E),
                Return,
                End,
            ]);
            ui!();
            get!("dot", "I");
            get!("dotBias", BIAS_TYPE);
            c.extend([
                call!(TEXT_DELEGATE, "modelToView", MAP),
                LocalTee(3),
                RefIsNull,
                If(E),
                Return,
                End,
                LocalGet(1),
            ]);
            component!();
            c.extend([
                call!(TEXT, "getCaretColor", "()Ljava/awt/Color;"),
                call!(G, "setColor", "(Ljava/awt/Color;)V"),
                LocalGet(1),
            ]);
            rect!(3, "x");
            rect!(3, "y");
            c.push(I32Const(1));
            rect!(3, "height");
            c.push(call!(G, "fillRect", "(IIII)V"));
        }
        _ => bail!("unexpected caret visual operation {key}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
