//! Current-value painting uses the live list renderer and its selection palette.
use super::*;
use unjw_swing::api::renderer;
const G: &str = "java/awt/Graphics";
const COLOR: &str = "()Ljava/awt/Color;";
const SET: &str = "(Ljava/awt/Color;)V";
const INT: ValType = ValType::I32;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let key = m.name.as_str();
    let mut c = vec![];
    nonnull(0, l, &mut c);
    let metal = m.class == METAL;
    let basic = l.classes.load(BASIC)?;
    let rect = l.classes.load(RECT)?;
    let ins = l.classes.load(INS)?;
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(class, &method($t, $k, $d), $t == LIST_RENDER)?
                    .0,
            )
        };
    }
    macro_rules! get {
        ($k:expr,$t:expr) => {
            field(basic, read_slot(l, class, m, BASIC, $k, $t)?, 0, &mut c)
        };
    }
    macro_rules! side {
        ($k:expr) => {
            field(ins, read_slot(l, class, m, INS, $k, "I")?, 7, &mut c)
        };
    }
    macro_rules! color {
        ($k:expr) => {
            c.extend([
                Call(l.string_literal(&$k.encode_utf16().collect::<Vec<_>>()).1),
                Call(l.call(
                    class,
                    &method(
                        laf::MANAGER,
                        "getColor",
                        "(Ljava/lang/Object;)Ljava/awt/Color;",
                    ),
                    false,
                )?),
            ])
        };
    }
    if key == "paint" {
        if metal {
            c.extend([
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                Call(
                    l.special_call(class, &method(BASIC, key, &m.descriptor), false)?
                        .0,
                ),
            ]);
        } else {
            c.extend([
                LocalGet(0),
                cast(basic),
                LocalGet(2),
                call!(BOX, "hasFocus", "()Z"),
                store(basic, slot(l, class, m, BASIC, "hasFocus", "Z")?),
                LocalGet(2),
                call!(BOX, "isEditable", "()Z"),
                I32Eqz,
                If(EMPTY),
                LocalGet(0),
                call!(BASIC, "rectangleForCurrentValue", spec::RECT),
                LocalSet(3),
            ]);
            for k in ["paintCurrentValueBackground", "paintCurrentValue"] {
                c.extend([LocalGet(0), LocalGet(1), LocalGet(3)]);
                get!("hasFocus", "Z");
                c.push(call!(BASIC, k, spec::PAINT));
            }
            c.push(End);
            get!("currentValuePane", spec::PANE);
            c.push(call!(PANE, "removeAll", "()V"));
        }
        c.push(End);
        return Ok(Body::new(vec![PAYLOAD], c));
    }
    get!("comboBox", BOX_TYPE);
    c.push(LocalSet(4));
    get!("listBox", jlist::LTYPE);
    c.push(LocalSet(5));
    for (k, i) in [("x", 8), ("y", 9), ("width", 10), ("height", 11)] {
        field(rect, read_slot(l, class, m, RECT, k, "I")?, 2, &mut c);
        c.push(LocalSet(i));
    }
    c.extend([
        LocalGet(3),
        If(BlockType::Result(INT)),
        LocalGet(0),
        LocalGet(4),
        call!(BASIC, "isPopupVisible", "(Ljavax/swing/JComboBox;)Z"),
        I32Eqz,
        Else,
        I32Const(0),
        End,
        LocalSet(12),
    ]);
    match (key, metal) {
        ("paintCurrentValueBackground", false) => {
            c.extend([
                LocalGet(1),
                call!(G, "getColor", COLOR),
                LocalSet(6),
                LocalGet(1),
                LocalGet(4),
                call!(BOX, "isEnabled", "()Z"),
                If(BlockType::Result(PAYLOAD)),
            ]);
            color!("ComboBox.background");
            c.push(Else);
            color!("ComboBox.disabledBackground");
            c.extend([
                End,
                call!(G, "setColor", SET),
                LocalGet(1),
                LocalGet(8),
                LocalGet(9),
                LocalGet(10),
                LocalGet(11),
                call!(G, "fillRect", "(IIII)V"),
                LocalGet(1),
                LocalGet(6),
                call!(G, "setColor", SET),
            ]);
        }
        ("paintCurrentValueBackground", true) => {
            for (k, d) in [("controlDkShadow", 0), ("controlShadow", 1)] {
                c.push(LocalGet(1));
                color!(k);
                c.extend([
                    call!(G, "setColor", SET),
                    LocalGet(1),
                    LocalGet(8),
                    I32Const(d),
                    I32Add,
                    LocalGet(9),
                    I32Const(d),
                    I32Add,
                    LocalGet(10),
                    I32Const(2 * d),
                    I32Sub,
                    LocalGet(11),
                    I32Const(2 * d + 1),
                    I32Sub,
                    call!(G, "drawRect", "(IIII)V"),
                ]);
            }
            get!("arrowButton", spec::ARROW);
            c.extend([
                LocalTee(6),
                RefIsNull,
                I32Eqz,
                LocalGet(12),
                I32And,
                If(EMPTY),
                LocalGet(1),
                LocalGet(5),
                call!(jlist::WIDGET, "getSelectionBackground", COLOR),
                call!(G, "setColor", SET),
                LocalGet(6),
                call!(PUSH, "getInsets", "()Ljava/awt/Insets;"),
                LocalSet(7),
            ]);
            for side in ["top", "bottom"] {
                side!(side);
                c.extend([
                    I32Const(2),
                    I32GtS,
                    If(EMPTY),
                    LocalGet(1),
                    LocalGet(8),
                    I32Const(2),
                    I32Add,
                    LocalGet(9),
                ]);
                if side == "top" {
                    c.extend([I32Const(2), I32Add]);
                } else {
                    c.extend([LocalGet(11), I32Add]);
                    side!(side);
                    c.push(I32Sub);
                }
                c.extend([LocalGet(10), I32Const(3), I32Sub]);
                side!(side);
                c.extend([I32Const(2), I32Sub, call!(G, "fillRect", "(IIII)V"), End]);
            }
            c.push(End);
        }
        (_, true) => {
            get!("arrowButton", spec::ARROW);
            c.extend([
                LocalTee(6),
                RefIsNull,
                If(EMPTY),
                I32Const(2),
                LocalSet(12),
                I32Const(4),
                LocalSet(13),
                Else,
                LocalGet(6),
                call!(PUSH, "getInsets", "()Ljava/awt/Insets;"),
                LocalSet(7),
            ]);
            side!("top");
            c.push(LocalTee(12));
            side!("bottom");
            c.extend([I32Add, LocalSet(13), End]);
            for (k, i, v, op) in [
                ("x", 8, I32Const(2), I32Add),
                ("width", 10, I32Const(3), I32Sub),
                ("y", 9, LocalGet(12), I32Add),
                ("height", 11, LocalGet(13), I32Sub),
            ] {
                c.extend([
                    LocalGet(2),
                    cast(rect),
                    LocalGet(i),
                    v,
                    op,
                    store(rect, slot(l, class, m, RECT, k, "I")?),
                ]);
            }
            c.extend([
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                Call(
                    l.special_call(class, &method(BASIC, key, spec::PAINT), false)?
                        .0,
                ),
            ]);
        }
        _ => {
            c.extend([
                LocalGet(4),
                call!(BOX, "getRenderer", "()Ljavax/swing/ListCellRenderer;"),
                LocalGet(5),
                LocalGet(4),
                call!(BOX, "getSelectedItem", GET),
                I32Const(-1),
                LocalGet(12),
                I32Const(0),
                call!(LIST_RENDER, "getListCellRendererComponent", RENDER),
                LocalTee(6),
                LocalGet(4),
                call!(BOX, "getFont", "()Ljava/awt/Font;"),
                call!(AWT, "setFont", "(Ljava/awt/Font;)V"),
            ]);
            for attr in ["Foreground", "Background"] {
                c.extend([
                    LocalGet(6),
                    LocalGet(12),
                    If(BlockType::Result(PAYLOAD)),
                    LocalGet(5),
                    call!(jlist::WIDGET, &format!("getSelection{attr}"), COLOR),
                    Else,
                    LocalGet(4),
                    call!(BOX, "isEnabled", "()Z"),
                    If(BlockType::Result(PAYLOAD)),
                    LocalGet(4),
                    call!(BOX, &format!("get{attr}"), COLOR),
                    Else,
                ]);
                color!(format!("ComboBox.disabled{attr}"));
                c.extend([End, End, call!(AWT, &format!("set{attr}"), SET)]);
            }
            get!("padding", spec::INSETS);
            c.extend([LocalTee(7), RefIsNull, I32Eqz, If(EMPTY)]);
            for (i, a, b) in [(8, "left", "right"), (9, "top", "bottom")] {
                c.push(LocalGet(i));
                side!(a);
                c.extend([I32Add, LocalSet(i), LocalGet(i + 2)]);
                side!(a);
                c.push(I32Sub);
                side!(b);
                c.extend([I32Sub, LocalSet(i + 2)]);
            }
            c.push(End);
            get!("currentValuePane", spec::PANE);
            c.extend([
                LocalGet(1),
                LocalGet(6),
                LocalGet(4),
                LocalGet(8),
                LocalGet(9),
                LocalGet(10),
                LocalGet(11),
                LocalGet(6),
            ]);
            let panel = l.classes.load("javax/swing/JPanel")?;
            l.type_test(panel, &mut c);
            c.push(call!(PANE, "paintComponent", renderer::VALIDATE));
        }
    }
    c.push(End);
    Ok(Body::new(
        vec![
            PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, INT, INT, INT, INT, INT, INT,
        ],
        c,
    ))
}
