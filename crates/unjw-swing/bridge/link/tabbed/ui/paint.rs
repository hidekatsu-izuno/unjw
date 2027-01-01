//! Tab painting goes through the protected hooks so application delegates can customize it.
use super::*;
use unjw_swing::api::{UTILITIES, basic_borders as bg, label_layout::WITH_COMPONENT};
mod borders;
mod shapes;
const G: &str = "java/awt/Graphics";
const COLOR: &str = "(Ljava/awt/Color;)V";
const BOX: &str = "(IIII)V";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    ops!(l, class, m, n, c);
    nonnull(0, l, &mut c);
    let arr = l.classes.load(spec::RECTS)?;
    let ints = l.classes.load("[I")?;
    match k {
        "paint" | "update" => {
            if k == "update" {
                c.extend([
                    LocalGet(2),
                    call!(COMPONENT, "isOpaque", "()Z"),
                    If(EMPTY),
                    LocalGet(1),
                    LocalGet(2),
                    call!(AWT, "getBackground", "()Ljava/awt/Color;"),
                    call!(G, "setColor", COLOR),
                    LocalGet(1),
                    I32Const(0),
                    I32Const(0),
                    LocalGet(2),
                    call!(AWT, "getWidth", "()I"),
                    LocalGet(2),
                    call!(AWT, "getHeight", "()I"),
                    call!(G, "fillRect", BOX),
                    End,
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(2),
                    call!(BASIC, "paint", spec::DRAW),
                ]);
            } else if n == METAL {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(2),
                    base!("paint", spec::DRAW),
                ]);
            } else {
                locals.extend([ValType::I32; 2]);
                c.push(LocalGet(0));
                pane!();
                c.extend([call!(BASIC, "getTabRunCount", RUNS), Drop]);
                pane!();
                c.extend([call!(PANE, "getSelectedIndex", "()I"), LocalSet(3)]);
                pane!();
                c.extend([call!(PANE, "getTabPlacement", "()I"), LocalSet(4)]);
                for key in ["paintTabArea", "paintContentBorder"] {
                    c.extend([
                        LocalGet(0),
                        LocalGet(1),
                        LocalGet(4),
                        LocalGet(3),
                        call!(BASIC, key, spec::AREA),
                    ]);
                }
            }
        }
        "paintTabArea" => {
            locals.extend([
                PAYLOAD,
                PAYLOAD,
                ValType::I32,
                ValType::I32,
                ValType::I32,
                PAYLOAD,
            ]);
            make!(RECT, 4);
            c.push(Drop);
            make!(RECT, 5);
            c.push(Drop);
            c.extend([
                LocalGet(1),
                call!(G, "getClipBounds", "()Ljava/awt/Rectangle;"),
                LocalSet(9),
            ]);
            macro_rules! draw {
                ($i:expr) => {{
                    c.extend([LocalGet(9), RefIsNull, If(INT), I32Const(1), Else]);
                    get!("rects", spec::RECTS);
                    c.extend([
                        cast(arr),
                        LocalGet($i),
                        ArrayGet(arr),
                        LocalGet(9),
                        call!(RECT, "intersects", "(Ljava/awt/Rectangle;)Z"),
                        End,
                        If(EMPTY),
                        LocalGet(0),
                        LocalGet(1),
                        LocalGet(2),
                    ]);
                    get!("rects", spec::RECTS);
                    c.extend([
                        LocalGet($i),
                        LocalGet(4),
                        LocalGet(5),
                        call!(BASIC, "paintTab", spec::TAB),
                        End,
                    ]);
                }};
            }
            get!("runCount", "I");
            c.extend([
                LocalSet(6),
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(6),
                I32Eqz,
                BrIf(1),
                LocalGet(6),
                I32Const(1),
                I32Sub,
                LocalSet(6),
            ]);
            get!("tabRuns", "[I");
            c.extend([
                cast(ints),
                LocalGet(6),
                ArrayGet(ints),
                LocalSet(7),
                LocalGet(0),
            ]);
            pane!();
            c.extend([
                call!(PANE, "getTabCount", "()I"),
                LocalGet(6),
                call!(BASIC, "lastTabInRun", "(II)I"),
                LocalSet(8),
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(7),
                LocalGet(8),
                I32GtS,
                BrIf(1),
                LocalGet(7),
                LocalGet(3),
                I32Ne,
                If(EMPTY),
            ]);
            draw!(7);
            c.extend([
                End,
                LocalGet(7),
                I32Const(1),
                I32Add,
                LocalSet(7),
                Br(0),
                End,
                End,
                Br(0),
                End,
                End,
                LocalGet(3),
                I32Const(0),
                I32GeS,
                If(EMPTY),
            ]);
            draw!(3);
            c.push(End);
        }
        "paintTab" => {
            locals.extend([PAYLOAD, ValType::I32, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(3),
                cast(arr),
                LocalGet(4),
                ArrayGet(arr),
                LocalSet(7),
            ]);
            pane!();
            c.extend([
                call!(PANE, "getSelectedIndex", "()I"),
                LocalGet(4),
                I32Eq,
                LocalSet(8),
            ]);
            for key in ["paintTabBackground", "paintTabBorder"] {
                c.extend([LocalGet(0), LocalGet(1), LocalGet(2), LocalGet(4)]);
                for key in ["x", "y", "width", "height"] {
                    read!(RECT, 7, key);
                }
                c.extend([LocalGet(8), call!(BASIC, key, spec::FACE)]);
            }
            pane!();
            c.extend([
                LocalGet(4),
                call!(PANE, "getTitleAt", "(I)Ljava/lang/String;"),
                LocalSet(9),
            ]);
            pane!();
            c.extend([
                call!(AWT, "getFont", "()Ljava/awt/Font;"),
                LocalSet(10),
                LocalGet(0),
                call!(BASIC, "getFontMetrics", spec::FONT),
                LocalSet(11),
                LocalGet(0),
                LocalGet(4),
                call!(BASIC, "getIconForTab", spec::GET_ICON),
                LocalSet(12),
            ]);
            for i in [0, 2, 11, 4, 9, 12, 7, 5, 6, 8] {
                c.push(LocalGet(i));
            }
            c.push(call!(BASIC, "layoutLabel", spec::LABEL));
            pane!();
            c.extend([
                LocalGet(4),
                call!(PANE, "getTabComponentAt", "(I)Ljava/awt/Component;"),
                RefIsNull,
                If(EMPTY),
            ]);
            for i in [0, 1, 2, 10, 11, 4, 9, 6, 8] {
                c.push(LocalGet(i));
            }
            c.push(call!(BASIC, "paintText", spec::TEXT));
            for i in [0, 1, 2, 4, 12, 5, 8] {
                c.push(LocalGet(i));
            }
            c.extend([call!(BASIC, "paintIcon", spec::PAINT_ICON), End]);
            for i in [0, 1, 2, 3, 4, 5, 6, 8] {
                c.push(LocalGet(i));
            }
            c.push(call!(BASIC, "paintFocusIndicator", spec::INDICATOR));
        }
        "layoutLabel" => {
            locals.extend([ValType::I32; 2]);
            pane!();
            c.extend([
                LocalGet(2),
                LocalGet(4),
                LocalGet(5),
                I32Const(0),
                I32Const(0),
                I32Const(0),
                I32Const(11),
                LocalGet(6),
                LocalGet(7),
                LocalGet(8),
            ]);
            get!("textIconGap", "I");
            c.extend([
                static_call!(UTILITIES, "layoutCompoundLabel", WITH_COMPONENT),
                Drop,
            ]);
            for (i, key) in [(10, "getTabLabelShiftX"), (11, "getTabLabelShiftY")] {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(3),
                    LocalGet(9),
                    call!(BASIC, key, spec::SHIFT),
                    LocalSet(i),
                ]);
            }
            for i in [7, 8] {
                c.extend([
                    LocalGet(i),
                    LocalGet(10),
                    LocalGet(11),
                    call!(RECT, "translate", "(II)V"),
                ]);
            }
        }
        "paintIcon" => {
            c.extend([LocalGet(4), RefIsNull, I32Eqz, If(EMPTY), LocalGet(4)]);
            pane!();
            c.push(LocalGet(1));
            read!(RECT, 5, "x");
            read!(RECT, 5, "y");
            c.extend([
                Call(
                    l.virtual_call(
                        class,
                        &method(
                            ICON,
                            "paintIcon",
                            "(Ljava/awt/Component;Ljava/awt/Graphics;II)V",
                        ),
                        true,
                    )?
                    .0,
                ),
                End,
            ]);
        }
        "paintText" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(1),
                LocalGet(3),
                call!(G, "setFont", "(Ljava/awt/Font;)V"),
                LocalGet(0),
                LocalGet(5),
                call!(BASIC, "getTextViewForTab", "(I)Ljavax/swing/text/View;"),
                LocalTee(9),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(9),
                LocalGet(1),
                LocalGet(7),
                call!(
                    "javax/swing/text/View",
                    "paint",
                    "(Ljava/awt/Graphics;Ljava/awt/Shape;)V"
                ),
                Return,
                End,
                LocalGet(1),
            ]);
            pane!();
            c.extend([
                LocalGet(5),
                call!(PANE, "getForegroundAt", "(I)Ljava/awt/Color;"),
                call!(G, "setColor", COLOR),
                LocalGet(1),
                LocalGet(6),
            ]);
            pane!();
            c.extend([
                LocalGet(5),
                call!(PANE, "getDisplayedMnemonicIndexAt", "(I)I"),
            ]);
            read!(RECT, 7, "x");
            read!(RECT, 7, "y");
            c.extend([
                LocalGet(4),
                call!(FM, "getAscent", "()I"),
                I32Add,
                static_call!(bg::GRAPHICS, "drawStringUnderlineCharAt", bg::STRING),
            ]);
        }
        "paintContentBorder" => return borders::bind(l, class, m),
        k if spec::EDGES.contains(&k) => return borders::bind(l, class, m),
        _ => return shapes::bind(l, class, m),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
