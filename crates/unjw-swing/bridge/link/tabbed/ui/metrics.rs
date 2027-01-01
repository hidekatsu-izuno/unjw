//! Insets, icon and custom header measurements, and baseline placement.
use super::*;
use unjw_swing::api::basic_html as html;
mod baseline;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    if k.starts_with("getBaseline") {
        return baseline::bind(l, class, m);
    }
    let mut c = vec![];
    let mut locals = vec![];
    ops!(l, class, m, n, c);
    if k != "rotateInsets" {
        nonnull(0, l, &mut c);
    }
    match k {
        "rotateInsets" => {
            let ty = l.classes.load(INS)?;
            let keys = ["top", "left", "bottom", "right"];
            for (place, order) in [
                (2, [1, 0, 3, 2]),
                (3, [2, 1, 0, 3]),
                (4, [1, 2, 3, 0]),
                (1, [0, 1, 2, 3]),
            ] {
                if place != 1 {
                    c.extend([LocalGet(2), I32Const(place), I32Eq, If(EMPTY)]);
                }
                for (dst, src) in keys.into_iter().zip(order) {
                    c.extend([LocalGet(1), cast(ty)]);
                    read!(INS, 0, keys[src]);
                    c.push(store(ty, slot(l, class, m, INS, dst, "I")?));
                }
                if place != 1 {
                    c.extend([Return, End]);
                }
            }
        }
        "getTabInsets" => get!("tabInsets", spec::INSETS),
        "getContentBorderInsets" => get!("contentBorderInsets", spec::INSETS),
        "getTabAreaInsets" | "getSelectedTabPadInsets" => {
            locals.push(PAYLOAD);
            let ty = l.classes.load(INS)?;
            get!(
                if k == "getTabAreaInsets" {
                    "tabAreaInsets"
                } else {
                    "selectedTabPadInsets"
                },
                spec::INSETS
            );
            c.extend([
                l.new_object(ty),
                LocalTee(2),
                I32Const(0),
                I32Const(0),
                I32Const(0),
                I32Const(0),
                ctor!(INS, "(IIII)V"),
                LocalGet(2),
                LocalGet(1),
                static_call!(BASIC, "rotateInsets", spec::ROTATE),
                LocalGet(2),
            ]);
        }
        "getFontMetrics" => {
            pane!();
            pane!();
            c.extend([
                call!(AWT, "getFont", "()Ljava/awt/Font;"),
                call!(
                    COMPONENT,
                    "getFontMetrics",
                    "(Ljava/awt/Font;)Ljava/awt/FontMetrics;"
                ),
            ]);
        }
        "getIconForTab" => {
            pane!();
            c.push(call!(AWT, "isEnabled", "()Z"));
            pane!();
            c.extend([
                LocalGet(1),
                call!(PANE, "isEnabledAt", "(I)Z"),
                I32And,
                If(OBJ),
            ]);
            pane!();
            c.extend([LocalGet(1), call!(PANE, "getIconAt", spec::GET_ICON), Else]);
            pane!();
            c.extend([
                LocalGet(1),
                call!(PANE, "getDisabledIconAt", spec::GET_ICON),
                End,
            ]);
        }
        "getTextViewForTab" => {
            locals.push(PAYLOAD);
            pane!();
            c.extend([
                LocalGet(1),
                call!(PANE, "getTitleAt", "(I)Ljava/lang/String;"),
                LocalTee(2),
                static_call!(html::HTML, "isHTMLString", html::IS_HTML),
                If(OBJ),
            ]);
            pane!();
            c.extend([
                LocalGet(2),
                static_call!(html::HTML, "createHTMLView", html::CREATE),
                Else,
                RefNull(NULL_REF),
                End,
            ]);
        }
        "getTabLabelShiftX" | "getTabLabelShiftY" if n == METAL => c.push(I32Const(0)),
        "getTabLabelShiftX" | "getTabLabelShiftY" => {
            let x = k.ends_with('X');
            locals.push(PAYLOAD);
            let arr = l.classes.load(spec::RECTS)?;
            c.extend([
                LocalGet(1),
                I32Const(1),
                I32And,
                I32Const(x.into()),
                I32Eq,
                If(INT),
            ]);
            get!("rects", spec::RECTS);
            c.extend([cast(arr), LocalGet(2), ArrayGet(arr), LocalSet(4)]);
            read!(RECT, 4, if x { "width" } else { "height" });
            c.extend([
                I32Const(1),
                I32And,
                Else,
                I32Const(-1),
                I32Const(1),
                LocalGet(1),
                I32Const(if x { 4 } else { 3 }),
                I32Eq,
            ]);
            if !x {
                c.extend([LocalGet(3), I32Xor]);
            }
            c.extend([Select, End]);
        }
        "getTabRunOverlay" if n == METAL => {
            c.extend([
                LocalGet(1),
                I32Const(1),
                I32And,
                If(INT),
                I32Const(0),
                Else,
                LocalGet(0),
                LocalGet(1),
                call!(BASIC, "calculateMaxTabHeight", "(I)I"),
                LocalGet(0),
                LocalGet(1),
                call!(BASIC, "calculateMaxTabWidth", "(I)I"),
                static_call!("java/lang/Math", "min", "(II)I"),
                I32Const(2),
                I32DivS,
                End,
            ]);
        }
        "getTabRunOverlay" => get!("tabRunOverlay", "I"),
        "calculateTabHeight"
        | "calculateTabWidth"
        | "calculateTabAreaWidth"
        | "calculateTabAreaHeight" => {
            let wide = k.ends_with("Width");
            let area = k.contains("Area");
            locals.extend([PAYLOAD, ValType::I32]);
            if area {
                c.extend([
                    LocalGet(2),
                    I32Const(0),
                    I32LeS,
                    If(EMPTY),
                    I32Const(0),
                    Return,
                    End,
                    LocalGet(0),
                    LocalGet(1),
                    call!(BASIC, "getTabRunOverlay", "(I)I"),
                    LocalSet(5),
                    LocalGet(2),
                    LocalGet(3),
                    LocalGet(5),
                    I32Sub,
                    I32Mul,
                    LocalGet(5),
                    I32Add,
                    LocalGet(0),
                    LocalGet(1),
                    call!(BASIC, "getTabAreaInsets", spec::GET_INSETS),
                    LocalSet(4),
                ]);
            } else {
                pane!();
                c.extend([
                    LocalGet(2),
                    call!(PANE, "getTabComponentAt", "(I)Ljava/awt/Component;"),
                    LocalTee(4),
                    RefIsNull,
                    If(INT),
                    LocalGet(0),
                    LocalGet(2),
                    call!(BASIC, "getTextViewForTab", "(I)Ljavax/swing/text/View;"),
                    LocalTee(4),
                    RefIsNull,
                    If(INT),
                ]);
                c.push(LocalGet(3));
                if wide {
                    pane!();
                    c.extend([
                        LocalGet(2),
                        call!(PANE, "getTitleAt", "(I)Ljava/lang/String;"),
                        call!(FM, "stringWidth", "(Ljava/lang/String;)I"),
                    ]);
                }
                c.extend([
                    Else,
                    LocalGet(4),
                    I32Const((!wide).into()),
                    call!("javax/swing/text/View", "getPreferredSpan", "(I)F"),
                    I32TruncSatF32S,
                    End,
                    LocalSet(5),
                    LocalGet(0),
                    LocalGet(2),
                    call!(BASIC, "getIconForTab", spec::GET_ICON),
                    LocalTee(4),
                    RefIsNull,
                    If(INT),
                    LocalGet(5),
                    Else,
                    LocalGet(5),
                    LocalGet(4),
                ]);
                if wide {
                    c.push(icon!("getIconWidth"));
                    get!("textIconGap", "I");
                    c.extend([I32Add, I32Add]);
                } else {
                    c.extend([
                        icon!("getIconHeight"),
                        static_call!("java/lang/Math", "max", "(II)I"),
                    ]);
                }
                c.extend([
                    End,
                    Else,
                    LocalGet(4),
                    call!(AWT, "getPreferredSize", "()Ljava/awt/Dimension;"),
                    LocalSet(4),
                ]);
                read!(DIM, 4, if wide { "width" } else { "height" });
                c.extend([
                    End,
                    I32Const(if wide { 3 } else { 2 }),
                    I32Add,
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(2),
                    call!(BASIC, "getTabInsets", "(II)Ljava/awt/Insets;"),
                    LocalSet(4),
                ]);
            }
            for key in if wide {
                ["left", "right"]
            } else {
                ["top", "bottom"]
            } {
                read!(INS, 4, key);
                c.push(I32Add);
            }
        }
        "calculateMaxTabHeight" | "calculateMaxTabWidth" => {
            let wide = k.ends_with("Width");
            locals.extend([PAYLOAD, ValType::I32, ValType::I32, ValType::I32, PAYLOAD]);
            c.extend([
                LocalGet(0),
                call!(BASIC, "getFontMetrics", spec::FONT),
                LocalTee(2),
                call!(FM, "getHeight", "()I"),
                LocalSet(3),
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(4),
            ]);
            pane!();
            c.extend([call!(PANE, "getTabCount", "()I"), I32GeS, BrIf(1)]);
            if n == METAL {
                pane!();
                c.extend([
                    LocalGet(4),
                    call!(PANE, "getIconAt", spec::GET_ICON),
                    LocalTee(6),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(6),
                    icon!("getIconHeight"),
                    LocalGet(3),
                    I32GtS,
                    If(EMPTY),
                ]);
                fetch!("tabInsets", spec::INSETS);
                c.push(LocalSet(6));
                read!(INS, 6, "top");
                read!(INS, 6, "bottom");
                c.extend([I32Add, LocalSet(5), Br(3), End, End]);
            } else {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(4),
                    LocalGet(if wide { 2 } else { 3 }),
                    if wide {
                        call!(BASIC, "calculateTabWidth", spec::WIDTH)
                    } else {
                        call!(BASIC, "calculateTabHeight", "(III)I")
                    },
                    LocalGet(5),
                    static_call!("java/lang/Math", "max", "(II)I"),
                    LocalSet(5),
                ]);
            }
            c.extend([
                LocalGet(4),
                I32Const(1),
                I32Add,
                LocalSet(4),
                Br(0),
                End,
                End,
            ]);
            if n == METAL {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    base!(k, "(I)I"),
                    LocalGet(5),
                    I32Sub,
                ]);
            } else {
                c.push(LocalGet(5));
            }
        }
        _ => bail!("unsupported tab metrics {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
