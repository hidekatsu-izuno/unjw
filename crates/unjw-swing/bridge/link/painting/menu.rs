//! Menu check, arrow, state-dependent icon and accelerator painting.
use super::*;
use ml::{HELPER as H, RESULT};
const MODEL: &str = "javax/swing/ButtonModel";
const COLOR: &str = "java/awt/Color";
const SET: &str = "(Ljava/awt/Color;)V";
const ICON: &str = "()Ljavax/swing/Icon;";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let k = m.name.as_str();
    ops!(l, class, m, c);
    let name = match k {
        "paintCheckIcon" => "Check",
        "paintArrowIcon" => "Arrow",
        "paintIcon" => "Icon",
        "paintAccText" => "Acc",
        _ => bail!("unknown menu painting operation"),
    };
    let item = l.signature(&m.descriptor)?.params.len() as u32;
    let (model, rect, icon) = (item + 1, item + 2, item + 3);
    let locals = vec![PAYLOAD; 4];
    let getter = if name == "Icon" {
        "getIcon".to_owned()
    } else {
        format!("get{name}Icon")
    };
    if name == "Acc" {
        c.extend([
            LocalGet(1),
            call!(H, "getAccText", "()Ljava/lang/String;"),
            LocalTee(icon),
            call!(STR, "isEmpty", "()Z"),
        ]);
    } else {
        c.extend([
            LocalGet(1),
            call!(H, &getter, ICON),
            LocalTee(icon),
            RefIsNull,
        ]);
    }
    c.extend([
        If(E),
        Return,
        End,
        LocalGet(1),
        call!(H, "getMenuItem", "()Ljavax/swing/JMenuItem;"),
        LocalTee(item),
        call!(ITEM, "getModel", "()Ljavax/swing/ButtonModel;"),
        LocalSet(model),
        LocalGet(2),
        call!(RESULT, &format!("get{name}Rect"), "()Ljava/awt/Rectangle;"),
        LocalSet(rect),
    ]);
    macro_rules! selected {
        () => {
            c.extend([
                LocalGet(model),
                call!(MODEL, "isArmed", "()Z"),
                If(BlockType::Result(I)),
                I32Const(1),
                Else,
                LocalGet(item),
                test!(MENU),
                If(BlockType::Result(I)),
                LocalGet(model),
                call!(MODEL, "isSelected", "()Z"),
                Else,
                I32Const(0),
                End,
                End,
            ])
        };
    }
    if name == "Acc" {
        let ty = l.classes.load(U)?;
        c.extend([
            Call(l.initialize(ty)),
            LocalGet(0),
            LocalGet(1),
            call!(H, "getAccFontMetrics", "()Ljava/awt/FontMetrics;"),
            call!(FM, "getFont", "()Ljava/awt/Font;"),
            call!(G, "setFont", "(Ljava/awt/Font;)V"),
            LocalGet(model),
            call!(MODEL, "isEnabled", "()Z"),
            If(E),
            LocalGet(0),
        ]);
        selected!();
        c.extend([
            If(BlockType::Result(PAYLOAD)),
            LocalGet(4),
            Else,
            LocalGet(5),
            End,
            call!(G, "setColor", SET),
            Else,
            LocalGet(0),
            LocalGet(3),
            RefIsNull,
            If(BlockType::Result(PAYLOAD)),
            LocalGet(item),
            call!(ITEM, "getBackground", "()Ljava/awt/Color;"),
            call!(COLOR, "brighter", "()Ljava/awt/Color;"),
            Else,
            LocalGet(3),
            End,
            call!(G, "setColor", SET),
            End,
        ]);
        for shadow in [false, true] {
            if shadow {
                c.extend([
                    LocalGet(model),
                    call!(MODEL, "isEnabled", "()Z"),
                    I32Eqz,
                    LocalGet(3),
                    RefIsNull,
                    I32And,
                    If(E),
                    LocalGet(0),
                    LocalGet(item),
                    call!(ITEM, "getBackground", "()Ljava/awt/Color;"),
                    call!(COLOR, "darker", "()Ljava/awt/Color;"),
                    call!(G, "setColor", SET),
                ]);
            }
            c.extend([LocalGet(item), LocalGet(0), LocalGet(icon)]);
            read!(RECT, rect, "x");
            if shadow {
                c.extend([I32Const(1), I32Sub]);
            }
            read!(RECT, rect, "y");
            c.extend([
                LocalGet(1),
                call!(
                    H,
                    if shadow {
                        "getFontMetrics"
                    } else {
                        "getAccFontMetrics"
                    },
                    "()Ljava/awt/FontMetrics;"
                ),
                call!(FM, "getAscent", "()I"),
                I32Add,
            ]);
            if shadow {
                c.extend([I32Const(1), I32Sub]);
            }
            c.push(stat!(U, "drawString", p::DRAW));
            if shadow {
                c.push(End);
            }
        }
    } else {
        if name == "Icon" {
            c.extend([
                LocalGet(model),
                call!(MODEL, "isEnabled", "()Z"),
                If(E),
                LocalGet(model),
                call!(MODEL, "isPressed", "()Z"),
                LocalGet(model),
                call!(MODEL, "isArmed", "()Z"),
                I32And,
                If(E),
                LocalGet(item),
                call!(ITEM, "getPressedIcon", ICON),
                LocalTee(icon),
                RefIsNull,
                If(E),
                LocalGet(item),
                call!(ITEM, "getIcon", ICON),
                LocalSet(icon),
                End,
                Else,
                LocalGet(item),
                call!(ITEM, "getIcon", ICON),
                LocalSet(icon),
                End,
                Else,
                LocalGet(item),
                call!(ITEM, "getDisabledIcon", ICON),
                LocalSet(icon),
                End,
                LocalGet(icon),
                RefIsNull,
                If(E),
                Return,
                End,
            ]);
        } else {
            selected!();
            c.extend([
                If(E),
                LocalGet(0),
                LocalGet(if name == "Arrow" { 3 } else { 4 }),
                call!(G, "setColor", SET),
            ]);
            if name == "Check" {
                c.extend([Else, LocalGet(0), LocalGet(3), call!(G, "setColor", SET)]);
            }
            c.extend([End, LocalGet(1), call!(H, "useCheckAndArrow", "()Z"), If(E)]);
        }
        c.extend([LocalGet(icon), LocalGet(item), LocalGet(0)]);
        for axis in ["x", "y"] {
            read!(RECT, rect, axis);
        }
        c.push(call!(
            "javax/swing/Icon",
            "paintIcon",
            "(Ljava/awt/Component;Ljava/awt/Graphics;II)V"
        ));
        if name != "Icon" {
            c.push(End);
        }
        if name != "Arrow" {
            c.extend([LocalGet(0), LocalGet(3), call!(G, "setColor", SET)]);
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
