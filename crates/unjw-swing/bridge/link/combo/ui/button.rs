//! Metal's embedded arrow button.
use super::*;
use unjw_swing::api::{component::ICON_TYPE, resources::ICON};
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let key = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), $t == ICON)?.0)
        };
    }
    macro_rules! get {
        ($k:expr,$t:expr) => {
            field(
                class,
                read_slot(l, class, m, spec::BUTTON, $k, $t)?,
                0,
                &mut c,
            )
        };
    }
    macro_rules! put {
        ($k:expr,$t:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, spec::BUTTON, $k, $t)?),
            ])
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    match key {
        "<init>" => {
            let base = l.classes.load(PUSH)?;
            let ctor = l
                .construct(class, &method(PUSH, "<init>", WRITE_TEXT), base, class)?
                .context("combo button base")?;
            c.extend([LocalGet(0), lit!(""), Call(ctor)]);
            let extra = u32::from(m.descriptor == spec::NEW_ICON_BUTTON);
            put!("comboBox", BOX_TYPE, LocalGet(1));
            put!("comboIcon", ICON_TYPE, LocalGet(2));
            put!("rendererPane", spec::PANE, LocalGet(3 + extra));
            put!("listBox", jlist::LTYPE, LocalGet(4 + extra));
            if extra == 1 {
                put!("iconOnly", "Z", LocalGet(3));
            }
            c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(BOX, "isEnabled", "()Z"),
                call!(spec::BUTTON, "setEnabled", "(Z)V"),
            ]);
        }
        "isFocusTraversable" => c.push(I32Const(0)),
        "setEnabled" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                Call(l.special_call(class, &method(PUSH, key, "(Z)V"), false)?.0),
            ]);
            get!("comboBox", BOX_TYPE);
            c.extend([LocalTee(2), RefIsNull, If(EMPTY), Return, End]);
            for prop in ["Background", "Foreground"] {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    If(BlockType::Result(PAYLOAD)),
                    LocalGet(2),
                    call!(BOX, &format!("get{prop}"), "()Ljava/awt/Color;"),
                    Else,
                    lit!(format!("ComboBox.disabled{prop}")),
                    Call(l.call(
                        class,
                        &method(
                            laf::MANAGER,
                            "getColor",
                            "(Ljava/lang/Object;)Ljava/awt/Color;",
                        ),
                        false,
                    )?),
                    End,
                    call!(PUSH, &format!("set{prop}"), "(Ljava/awt/Color;)V"),
                ]);
            }
        }
        "getMinimumSize" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(0),
                call!(PUSH, "getInsets", "()Ljava/awt/Insets;"),
                LocalSet(1),
            ]);
            let ins = l.classes.load(INS)?;
            let dim = l.allocate(class, DIM)?;
            let ctor = l
                .construct(class, &method(DIM, "<init>", "(II)V"), dim, dim)?
                .context("button size")?;
            c.extend([l.new_object(dim), LocalTee(2)]);
            for (k, a, b) in [
                ("getIconWidth", "left", "right"),
                ("getIconHeight", "top", "bottom"),
            ] {
                get!("comboIcon", ICON_TYPE);
                c.push(call!(ICON, k, "()I"));
                for side in [a, b] {
                    field(ins, read_slot(l, class, m, INS, side, "I")?, 1, &mut c);
                    c.push(I32Add);
                }
            }
            c.extend([Call(ctor), LocalGet(2)]);
        }
        "paintComponent" => {
            locals.extend([PAYLOAD, PAYLOAD, ValType::I32, ValType::I32]);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                Call(
                    l.special_call(class, &method(PUSH, key, &m.descriptor), false)?
                        .0,
                ),
                LocalGet(0),
                call!(PUSH, "getInsets", "()Ljava/awt/Insets;"),
                LocalSet(3),
            ]);
            get!("comboIcon", ICON_TYPE);
            c.extend([LocalTee(2), RefIsNull, If(EMPTY), Return, End]);
            let ins = l.classes.load(INS)?;
            for (axis, a, b, i) in [
                ("Width", "left", "right", 4),
                ("Height", "top", "bottom", 5),
            ] {
                c.extend([LocalGet(0), call!(PUSH, &format!("get{axis}"), "()I")]);
                for side in [a, b] {
                    field(ins, read_slot(l, class, m, INS, side, "I")?, 3, &mut c);
                    c.push(I32Sub);
                }
                c.extend([LocalTee(i), I32Const(0), I32LeS, If(EMPTY), Return, End]);
            }
            c.extend([LocalGet(2), LocalGet(0), LocalGet(1)]);
            for (axis, side, i) in [("Width", "left", 4), ("Height", "top", 5)] {
                get!("iconOnly", "Z");
                c.extend([
                    If(BlockType::Result(ValType::I32)),
                    LocalGet(0),
                    call!(PUSH, &format!("get{axis}"), "()I"),
                    I32Const(2),
                    I32DivS,
                    LocalGet(2),
                    call!(ICON, &format!("getIcon{axis}"), "()I"),
                    I32Const(2),
                    I32DivS,
                    I32Sub,
                    Else,
                ]);
                field(ins, read_slot(l, class, m, INS, side, "I")?, 3, &mut c);
                if i == 4 {
                    get!("comboBox", BOX_TYPE);
                    c.extend([
                        call!(
                            BOX,
                            "getComponentOrientation",
                            "()Ljava/awt/ComponentOrientation;"
                        ),
                        call!("java/awt/ComponentOrientation", "isLeftToRight", "()Z"),
                        If(BlockType::Result(ValType::I32)),
                        LocalGet(4),
                        I32Const(1),
                        I32Sub,
                        LocalGet(2),
                        call!(ICON, "getIconWidth", "()I"),
                        I32Sub,
                        Else,
                        I32Const(0),
                        End,
                        I32Add,
                    ]);
                } else {
                    c.extend([
                        LocalGet(5),
                        I32Const(1),
                        I32Sub,
                        I32Const(2),
                        I32DivS,
                        I32Add,
                        LocalGet(2),
                        call!(ICON, "getIconHeight", "()I"),
                        I32Const(2),
                        I32DivS,
                        I32Sub,
                    ]);
                }
                c.push(End);
            }
            c.push(call!(
                ICON,
                "paintIcon",
                "(Ljava/awt/Component;Ljava/awt/Graphics;II)V"
            ));
        }
        _ => {
            let (k, t) = match key {
                "getComboBox" | "setComboBox" => ("comboBox", BOX_TYPE),
                "getComboIcon" | "setComboIcon" => ("comboIcon", ICON_TYPE),
                _ => ("iconOnly", "Z"),
            };
            if key.starts_with("set") {
                put!(k, t, LocalGet(1));
            } else {
                get!(k, t);
            }
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
