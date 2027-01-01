//! Shared measurement and painting of the check, label, accelerator and arrow.
use super::*;
const G: &str = "java/awt/Graphics";
const FONT: &str = "java/awt/FontMetrics";
const RECT: &str = "java/awt/Rectangle";
const COLOR: &str = "()Ljava/awt/Color;";
const SET_COLOR: &str = "(Ljava/awt/Color;)V";
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut locals = vec![];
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
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, BASE, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! read {
        ($t:expr,$i:expr,$k:expr) => {
            field(
                l.classes.load($t)?,
                read_slot(l, class, m, $t, $k, "I")?,
                $i,
                &mut c,
            )
        };
    }
    macro_rules! selected {
        () => {
            c.extend([
                LocalGet(2),
                call!(ITEM, "isArmed", "()Z"),
                LocalGet(2),
                RefTestNonNull(HeapType::Concrete(l.classes.load(MENU)?)),
                LocalGet(2),
                call!(B, "isSelected", "()Z"),
                I32And,
                I32Or,
            ])
        };
    }
    match k {
        "update" => c.extend([
            LocalGet(0),
            LocalGet(1),
            LocalGet(2),
            call!(BASE, "paint", button::PAINT),
        ]),
        "getPreferredSize" | "paint" => {
            let paint = k == "paint";
            c.extend([LocalGet(0), LocalGet(1)]);
            if paint {
                c.push(LocalGet(2));
            }
            get!("checkIcon", ICON_TYPE);
            get!("arrowIcon", ICON_TYPE);
            if paint {
                get!("selectionBackground", ui::COLOR);
                get!("selectionForeground", ui::COLOR);
            }
            get!("defaultTextIconGap", "I");
            c.push(if paint {
                call!(BASE, "paintMenuItem", ui::DRAW)
            } else {
                call!(BASE, "getPreferredMenuItemSize", ui::MEASURE)
            });
        }
        "getMinimumSize" | "getMaximumSize" => {
            if n == ui::MENU {
                locals.push(PAYLOAD);
                get!("menuItem", ui::ITEM);
                c.extend([
                    call!(MENU, "isTopLevelMenu", "()Z"),
                    If(E),
                    LocalGet(1),
                    call!(JC, "getPreferredSize", "()Ljava/awt/Dimension;"),
                    LocalSet(2),
                ]);
                if k == "getMaximumSize" {
                    c.extend([
                        LocalGet(2),
                        cast(l.classes.load(DIM)?),
                        I32Const(32767),
                        store(l.classes.load(DIM)?, slot(l, class, m, DIM, "height", "I")?),
                    ]);
                }
                c.extend([LocalGet(2), Return, End, RefNull(NULL_REF)]);
            } else {
                locals.extend([PAYLOAD; 2]);
                caption::size(l, class, m, &mut c, true)?;
            }
        }
        "paintBackground" => {
            locals.extend([PAYLOAD, I]);
            selected!();
            c.extend([
                LocalTee(5),
                LocalGet(2),
                call!(JC, "isOpaque", "()Z"),
                I32Or,
                If(E),
                LocalGet(1),
                call!(G, "getColor", COLOR),
                LocalSet(4),
                LocalGet(1),
                LocalGet(5),
                If(BlockType::Result(PAYLOAD)),
                LocalGet(3),
                Else,
                LocalGet(2),
                call!(AWT, "getBackground", COLOR),
                End,
                call!(G, "setColor", SET_COLOR),
                LocalGet(1),
                I32Const(0),
                I32Const(0),
                LocalGet(2),
                call!(AWT, "getWidth", "()I"),
                LocalGet(2),
                call!(AWT, "getHeight", "()I"),
                call!(G, "fillRect", "(IIII)V"),
                LocalGet(1),
                LocalGet(4),
                call!(G, "setColor", SET_COLOR),
                End,
            ]);
        }

        "paintText" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(2),
                LocalGet(1),
                stat!(
                    unjw_swing::api::painting::UTILS,
                    "getFontMetrics",
                    "(Ljavax/swing/JComponent;Ljava/awt/Graphics;)Ljava/awt/FontMetrics;"
                ),
                LocalSet(5),
            ]);
            macro_rules! draw {
                ($offset:expr) => {{
                    c.extend([
                        LocalGet(2),
                        LocalGet(1),
                        LocalGet(4),
                        LocalGet(2),
                        call!(B, "getDisplayedMnemonicIndex", "()I"),
                    ]);
                    read!(RECT, 3, "x");
                    c.extend([I32Const($offset), I32Add]);
                    read!(RECT, 3, "y");
                    c.extend([
                        LocalGet(5),
                        call!(FONT, "getAscent", "()I"),
                        I32Add,
                        I32Const($offset),
                        I32Add,
                        stat!(
                            unjw_swing::api::painting::UTILS,
                            "drawStringUnderlineCharAt",
                            "(Ljavax/swing/JComponent;Ljava/awt/Graphics;Ljava/lang/String;III)V"
                        ),
                    ]);
                }};
            }
            c.extend([
                LocalGet(2),
                call!(B, "getModel", GET_MODEL),
                Call(
                    l.virtual_call(class, &method(MODEL, "isEnabled", "()Z"), true)?
                        .0,
                ),
                If(E),
            ]);
            selected!();
            c.extend([If(E), LocalGet(1)]);
            get!("selectionForeground", ui::COLOR);
            c.extend([call!(G, "setColor", SET_COLOR), End]);
            draw!(0);
            c.extend([
                Else,
                lit!("MenuItem.disabledForeground"),
                stat!(MANAGER, "getColor", "(Ljava/lang/Object;)Ljava/awt/Color;"),
                LocalTee(6),
                RefIsNull,
                If(E),
            ]);
            for (op, offset) in [("brighter", 0), ("darker", -1)] {
                c.extend([
                    LocalGet(1),
                    LocalGet(2),
                    call!(AWT, "getBackground", COLOR),
                    call!("java/awt/Color", op, COLOR),
                    call!(G, "setColor", SET_COLOR),
                ]);
                draw!(offset);
            }
            c.extend([
                Else,
                LocalGet(1),
                LocalGet(6),
                call!(G, "setColor", SET_COLOR),
            ]);
            draw!(0);
            c.extend([End, End]);
        }
        "getPreferredMenuItemSize" | "paintMenuItem" => return layout::bind(l, class, m, c),
        _ => bail!("unknown menu painting method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
