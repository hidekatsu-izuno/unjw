//! Honor TableHeader.rightAlignSortArrow while reserving the original icon's
//! space for text clipping. Use SwingUtilities for the vertical position.
use super::*;
use unjw_swing::api::{
    component::ICON_TYPE, label_layout::WITH_COMPONENT, resources::ICON,
    table_header::paint::arrow as spec,
};
const G: &str = "java/awt/Graphics";
const COLOR: &str = "Ljava/awt/Color;";
const TEXT: &str = "Ljava/lang/String;";
const OBJECT: BlockType = BlockType::Result(PAYLOAD);
const I: BlockType = BlockType::Result(ValType::I32);
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), $t == ICON)?.0)
        };
    }
    macro_rules! get {
        ($key:expr,$d:expr) => {
            field(class, read_slot(l, class, m, n, $key, $d)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($key:expr,$d:expr,$i:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet($i),
                store(class, slot(l, class, m, n, $key, $d)?),
            ])
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    match k {
        "<init>" if n == spec::ICON => {
            c.extend([LocalGet(2), RefIsNull, If(EMPTY)]);
            throw(Builtin::IllegalArgumentException, l, &mut c);
            c.push(End);
            put!("ascending", "Z", 1);
            if d == spec::COLOR {
                put!("color", COLOR, 2);
            } else {
                put!("colorKey", TEXT, 2);
            }
        }
        "<init>" => {}
        "getIconWidth" | "getIconHeight" => {
            let width = k == "getIconWidth";
            if n == spec::ICON {
                c.push(I32Const(if width { 17 } else { 7 }));
            } else {
                get!(if width { "width" } else { "height" }, "I");
            }
        }
        "paintIcon" if n == spec::EMPTY => {}
        "paintIcon" => {
            locals.extend([PAYLOAD, ValType::I32]);
            c.push(LocalGet(2));
            get!("color", COLOR);
            c.extend([LocalTee(5), RefIsNull, If(OBJECT)]);
            get!("colorKey", TEXT);
            c.extend([
                Call(l.call(
                    class,
                    &method(
                        laf::MANAGER,
                        "getColor",
                        "(Ljava/lang/Object;)Ljava/awt/Color;",
                    ),
                    false,
                )?),
                Else,
                LocalGet(5),
                End,
                call!(G, "setColor", "(Ljava/awt/Color;)V"),
            ]);
            get!("ascending", "Z");
            c.push(LocalSet(6));
            for row in 0..5 {
                c.extend([
                    LocalGet(2),
                    LocalGet(3),
                    I32Const(9 - row),
                    I32Add,
                    LocalGet(4),
                    LocalGet(6),
                    If(I),
                    I32Const(row),
                    Else,
                    I32Const(4 - row),
                    End,
                    I32Add,
                    I32Const(row * 2 + 1),
                    I32Const(1),
                    call!(G, "fillRect", "(IIII)V"),
                ]);
            }
        }
        "paintComponent" => {
            // 2 sort arrow, 3 placeholder, 4 insets, 5 view, 6 icon bounds, 7 text bounds.
            locals.extend([PAYLOAD; 6]);
            let paint = l
                .special_call(class, &method(DEFAULT_RENDERER, k, d), false)?
                .0;
            c.extend([
                lit!("TableHeader.rightAlignSortArrow"),
                Call(l.call(
                    class,
                    &method(laf::MANAGER, "getBoolean", "(Ljava/lang/Object;)Z"),
                    false,
                )?),
            ]);
            get!("sortArrow", ICON_TYPE);
            c.extend([LocalTee(2), RefIsNull, I32Eqz, I32And, If(EMPTY)]);
            get!("emptyIcon", spec::HOLDER);
            c.extend([LocalTee(3), RefIsNull, If(EMPTY)]);
            let empty = l.allocate(class, spec::EMPTY)?;
            let ctor = l
                .construct(class, &method(spec::EMPTY, "<init>", "()V"), empty, empty)?
                .context("header placeholder")?;
            c.extend([l.new_object(empty), LocalTee(3), Call(ctor)]);
            put!("emptyIcon", spec::HOLDER, 3);
            c.push(End);
            for (field_name, read) in [("width", "getIconWidth"), ("height", "getIconHeight")] {
                c.extend([
                    LocalGet(3),
                    cast(empty),
                    LocalGet(2),
                    call!(ICON, read, "()I"),
                    store(empty, slot(l, class, m, spec::EMPTY, field_name, "I")?),
                ]);
            }
            c.extend([
                LocalGet(0),
                LocalGet(3),
                call!(LABEL, "setIcon", "(Ljavax/swing/Icon;)V"),
                LocalGet(0),
                LocalGet(1),
                Call(paint),
                LocalGet(0),
                call!(COMPONENT, "getInsets", "()Ljava/awt/Insets;"),
                LocalSet(4),
            ]);
            let ins = l.classes.load(INSETS)?;
            macro_rules! side {
                ($key:expr) => {
                    field(ins, read_slot(l, class, m, INSETS, $key, "I")?, 4, &mut c)
                };
            }
            let rect = l.allocate(class, RECT)?;
            let init = l
                .construct(class, &method(RECT, "<init>", "(IIII)V"), rect, rect)?
                .context("header view")?;
            c.extend([l.new_object(rect), LocalTee(5)]);
            side!("left");
            side!("top");
            for (read, x, y) in [
                ("getWidth", "left", "right"),
                ("getHeight", "top", "bottom"),
            ] {
                c.extend([LocalGet(0), call!(AWT, read, "()I")]);
                side!(x);
                side!(y);
                c.extend([I32Add, I32Sub]);
            }
            c.push(Call(init));
            let zero = l
                .construct(class, &method(RECT, "<init>", "()V"), rect, rect)?
                .context("header bounds")?;
            for i in [6, 7] {
                c.extend([l.new_object(rect), LocalTee(i), Call(zero)]);
            }
            c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(G, "getFontMetrics", "()Ljava/awt/FontMetrics;"),
                LocalGet(0),
                call!(LABEL, "getText", "()Ljava/lang/String;"),
                LocalGet(2),
            ]);
            for read in [
                "getVerticalAlignment",
                "getHorizontalAlignment",
                "getVerticalTextPosition",
                "getHorizontalTextPosition",
            ] {
                c.extend([LocalGet(0), call!(LABEL, read, "()I")]);
            }
            c.extend([
                LocalGet(5),
                LocalGet(6),
                LocalGet(7),
                LocalGet(0),
                call!(LABEL, "getIconTextGap", "()I"),
                Call(l.call(
                    class,
                    &method(
                        "javax/swing/SwingUtilities",
                        "layoutCompoundLabel",
                        WITH_COMPONENT,
                    ),
                    false,
                )?),
                Drop,
                LocalGet(2),
                LocalGet(0),
                LocalGet(1),
                LocalGet(0),
                call!(AWT, "getWidth", "()I"),
            ]);
            side!("right");
            c.extend([
                I32Sub,
                LocalGet(2),
                call!(ICON, "getIconWidth", "()I"),
                I32Sub,
            ]);
            field(rect, read_slot(l, class, m, RECT, "y", "I")?, 6, &mut c);
            c.extend([
                call!(ICON, "paintIcon", spec::DRAW),
                Else,
                LocalGet(0),
                LocalGet(1),
                Call(paint),
                End,
            ]);
        }
        _ => bail!("sort icon {k}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
