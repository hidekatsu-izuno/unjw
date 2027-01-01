//! Title text, frame icon and palette background use guest AWT graphics.
use super::*;
const FM: &str = "java/awt/FontMetrics";
const I: BlockType = BlockType::Result(INT);
const OBJ: BlockType = BlockType::Result(PAYLOAD);
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let k = m.name.as_str();
    let n = m.class.as_str();
    let mut c = vec![];
    nonnull(0, l, &mut c);
    let title = l.classes.load(t::TITLE)?;
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), $t == ICON)?.0)
        };
    }
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(title, read_slot(l, class, m, t::TITLE, $k, $d)?, 2, &mut c)
        };
    }
    macro_rules! color {
        ($key:expr) => {
            c.extend([
                LocalGet(1),
                Call(l.string_literal(&$key.encode_utf16().collect::<Vec<_>>()).1),
                Call(l.call(
                    class,
                    &method(
                        laf::MANAGER,
                        "getColor",
                        "(Ljava/lang/Object;)Ljava/awt/Color;",
                    ),
                    false,
                )?),
                call!(G, "setColor", "(Ljava/awt/Color;)V"),
            ])
        };
    }
    macro_rules! title_color {
        ($a:expr,$b:expr) => {{
            c.extend([
                LocalGet(1),
                LocalGet(3),
                call!(FRAME, "isSelected", "()Z"),
                If(OBJ),
            ]);
            get!($a, t::COLOR_REF);
            c.push(Else);
            get!($b, t::COLOR_REF);
            c.extend([End, call!(G, "setColor", "(Ljava/awt/Color;)V")]);
        }};
    }
    if n == t::BAR {
        field(
            class,
            read_slot(l, class, m, n, "this$0", t::TYPE)?,
            0,
            &mut c,
        );
    } else {
        c.push(LocalGet(0));
    }
    c.push(LocalSet(2));
    get!("frame", desk::TYPE);
    c.extend([
        LocalSet(3),
        LocalGet(0),
        call!(COMP, "getWidth", "()I"),
        LocalSet(8),
        LocalGet(0),
        call!(COMP, "getHeight", "()I"),
        LocalSet(9),
    ]);
    match k {
        "paint" => {
            c.extend([
                LocalGet(3),
                call!(FRAME, "getFrameIcon", "()Ljavax/swing/Icon;"),
                LocalTee(4),
                RefIsNull,
                If(E),
                Call(
                    l.string_literal(&"InternalFrame.icon".encode_utf16().collect::<Vec<_>>())
                        .1,
                ),
                Call(l.call(class, &method(laf::MANAGER, "getIcon", GET_ICON), false)?),
                LocalSet(4),
                End,
                LocalGet(4),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(4),
                LocalGet(0),
                LocalGet(1),
                I32Const(0),
                I32Const(0),
                call!(
                    ICON,
                    "paintIcon",
                    "(Ljava/awt/Component;Ljava/awt/Graphics;II)V"
                ),
                End,
            ]);
        }
        "paintPalette" | "paintTitleBackground" => {
            if k == "paintPalette" {
                color!("primaryControlShadow");
            } else {
                title_color!("selectedTitleColor", "notSelectedTitleColor");
            }
            c.extend([
                LocalGet(1),
                I32Const(0),
                I32Const(0),
                LocalGet(8),
                LocalGet(9),
                call!(G, "fillRect", "(IIII)V"),
            ]);
            if k == "paintPalette" {
                color!("primaryControlDkShadow");
                c.extend([
                    LocalGet(1),
                    I32Const(0),
                    LocalGet(9),
                    I32Const(1),
                    I32Sub,
                    LocalGet(8),
                    LocalGet(9),
                    I32Const(1),
                    I32Sub,
                    call!(G, "drawLine", "(IIII)V"),
                ]);
            }
        }
        _ => {
            if n == t::METAL_TITLE {
                c.extend([
                    LocalGet(0),
                    call!(t::TITLE, "paletteHeight", "()I"),
                    I32Const(0),
                    I32GeS,
                    If(E),
                    LocalGet(0),
                    LocalGet(1),
                    call!(n, "paintPalette", t::GRAPHICS),
                    Return,
                    End,
                ]);
            }
            c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(t::TITLE, "paintTitleBackground", t::GRAPHICS),
                LocalGet(3),
                call!(
                    FRAME,
                    "getComponentOrientation",
                    "()Ljava/awt/ComponentOrientation;"
                ),
                call!("java/awt/ComponentOrientation", "isLeftToRight", "()Z"),
                LocalSet(10),
                I32Const(2),
                LocalSet(11),
            ]);
            if n == t::METAL_TITLE {
                c.extend([
                    LocalGet(3),
                    call!(FRAME, "getFrameIcon", "()Ljavax/swing/Icon;"),
                    LocalTee(4),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(4),
                    call!(ICON, "getIconWidth", "()I"),
                    I32Const(10),
                    I32Add,
                    LocalSet(11),
                    LocalGet(4),
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(10),
                    If(I),
                    I32Const(5),
                    Else,
                    LocalGet(8),
                    LocalGet(11),
                    I32Sub,
                    I32Const(5),
                    I32Add,
                    End,
                    LocalGet(9),
                    LocalGet(4),
                    call!(ICON, "getIconHeight", "()I"),
                    I32Sub,
                    I32Const(2),
                    I32DivS,
                    call!(
                        ICON,
                        "paintIcon",
                        "(Ljava/awt/Component;Ljava/awt/Graphics;II)V"
                    ),
                    End,
                ]);
            } else {
                get!("menuBar", t::BAR_REF);
                c.extend([
                    LocalTee(4),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(4),
                    call!(COMP, "getWidth", "()I"),
                    I32Const(4),
                    I32Add,
                    LocalSet(11),
                    End,
                ]);
            }
            c.extend([
                LocalGet(3),
                call!(FRAME, "getTitle", GET_TEXT),
                LocalTee(4),
                RefIsNull,
                If(E),
                Return,
                End,
                LocalGet(1),
                call!(G, "getFont", "()Ljava/awt/Font;"),
                LocalSet(5),
                LocalGet(1),
                LocalGet(0),
                call!(COMP, "getFont", "()Ljava/awt/Font;"),
                call!(G, "setFont", "(Ljava/awt/Font;)V"),
                LocalGet(1),
                call!(G, "getFontMetrics", "()Ljava/awt/FontMetrics;"),
                LocalSet(6),
            ]);
            title_color!("selectedTextColor", "notSelectedTextColor");
            c.extend([
                LocalGet(8),
                LocalGet(11),
                I32Sub,
                I32Const(3),
                I32Sub,
                LocalSet(12),
            ]);
            for (key, _, enable) in t::BUTTONS.into_iter().rev() {
                c.extend([LocalGet(3), call!(FRAME, enable, "()Z"), If(E)]);
                get!(key, t::BUTTON_REF);
                c.extend([
                    LocalTee(7),
                    call!(COMP, "getX", "()I"),
                    I32Const(0),
                    I32GtS,
                    If(E),
                    LocalGet(10),
                    If(I),
                    LocalGet(7),
                    call!(COMP, "getX", "()I"),
                    Else,
                    LocalGet(8),
                    LocalGet(7),
                    call!(COMP, "getX", "()I"),
                    I32Sub,
                    LocalGet(7),
                    call!(COMP, "getWidth", "()I"),
                    I32Sub,
                    End,
                    LocalGet(11),
                    I32Sub,
                    I32Const(3),
                    I32Sub,
                    LocalSet(12),
                    End,
                    End,
                ]);
            }
            c.extend([
                LocalGet(0),
                LocalGet(4),
                LocalGet(6),
                LocalGet(12),
                call!(t::TITLE, "getTitle", t::GET_TITLE),
                LocalSet(4),
                LocalGet(1),
                LocalGet(4),
                LocalGet(10),
                If(I),
                LocalGet(11),
                Else,
                LocalGet(8),
                LocalGet(11),
                I32Sub,
                LocalGet(6),
                LocalGet(4),
                call!(FM, "stringWidth", "(Ljava/lang/String;)I"),
                I32Sub,
                End,
                LocalGet(9),
                LocalGet(6),
                call!(FM, "getAscent", "()I"),
                I32Add,
                LocalGet(6),
                call!(FM, "getLeading", "()I"),
                I32Sub,
                LocalGet(6),
                call!(FM, "getDescent", "()I"),
                I32Sub,
                I32Const(2),
                I32DivS,
                call!(G, "drawString", "(Ljava/lang/String;II)V"),
                LocalGet(1),
                LocalGet(5),
                call!(G, "setFont", "(Ljava/awt/Font;)V"),
            ]);
        }
    }
    let mut locals = vec![PAYLOAD; 6];
    locals.extend([INT; 5]);
    c.push(End);
    Ok(Body::new(locals, c))
}
