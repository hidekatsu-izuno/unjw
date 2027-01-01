//! Title width includes the shortened title and only the permitted controls.
use super::*;
const I: BlockType = BlockType::Result(INT);
const FM: &str = "java/awt/FontMetrics";
const STRING: &str = "java/lang/String";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let k = m.name.as_str();
    let mut c = vec![];
    nonnull(0, l, &mut c);
    if k == "addLayoutComponent" || k == "removeLayoutComponent" {
        c.push(End);
        return Ok(Body::new(vec![], c));
    }
    let title = l.classes.load(t::TITLE)?;
    let metal = l.classes.load(t::METAL_TITLE)?;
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
    macro_rules! flag {
        ($k:expr) => {
            c.extend([LocalGet(3), call!(FRAME, $k, "()Z")])
        };
    }
    macro_rules! choose {
        ($i:expr,$a:expr,$b:expr) => {
            c.extend([LocalGet($i), If(I), I32Const($a), Else, I32Const($b), End])
        };
    }
    macro_rules! spacing {
        ($button:expr) => {{
            if $button == "closeButton" {
                c.extend([
                    LocalGet(9),
                    I32Const(0),
                    I32GeS,
                    If(I),
                    I32Const(3),
                    Else,
                    I32Const(4),
                    End,
                ]);
            } else {
                if $button == "iconButton" {
                    flag!("isMaximizable");
                    c.extend([If(I), I32Const(2), Else]);
                }
                flag!("isClosable");
                c.extend([If(I), I32Const(10), Else, I32Const(4), End]);
                if $button == "iconButton" {
                    c.push(End);
                }
            }
        }};
    }
    field(
        class,
        read_slot(l, class, m, t::LAYOUT, "this$0", t::TYPE)?,
        0,
        &mut c,
    );
    c.push(LocalTee(2));
    l.type_test(metal, &mut c);
    c.push(LocalSet(8));
    get!("frame", desk::TYPE);
    c.push(LocalSet(3));
    c.extend([
        LocalGet(2),
        call!(t::TITLE, "paletteHeight", "()I"),
        LocalSet(9),
        LocalGet(3),
        call!(FRAME, "getFrameIcon", "()Ljavax/swing/Icon;"),
        LocalTee(4),
        RefIsNull,
        I32Eqz,
        If(E),
        LocalGet(4),
        call!(ICON, "getIconHeight", "()I"),
        LocalSet(10),
        End,
    ]);
    if k == "layoutContainer" {
        c.extend([
            LocalGet(3),
            call!(
                FRAME,
                "getComponentOrientation",
                "()Ljava/awt/ComponentOrientation;"
            ),
            call!("java/awt/ComponentOrientation", "isLeftToRight", "()Z"),
            LocalSet(11),
            LocalGet(2),
            call!(COMPONENT, "getWidth", "()I"),
            LocalSet(12),
            LocalGet(2),
            call!(COMPONENT, "getHeight", "()I"),
            LocalSet(13),
            I32Const(16),
            LocalSet(14),
            I32Const(14),
            LocalSet(15),
        ]);
        get!("closeButton", t::BUTTON_REF);
        c.extend([
            call!(PUSH, "getIcon", "()Ljavax/swing/Icon;"),
            LocalTee(4),
            RefIsNull,
            I32Eqz,
            If(E),
            LocalGet(4),
            call!(ICON, "getIconHeight", "()I"),
            LocalSet(15),
            LocalGet(8),
            If(E),
            LocalGet(4),
            call!(ICON, "getIconWidth", "()I"),
            LocalSet(14),
            End,
            End,
        ]);
        get!("menuBar", t::BAR_REF);
        c.extend([
            LocalTee(4),
            RefIsNull,
            I32Eqz,
            If(E),
            LocalGet(4),
            LocalGet(11),
            If(I),
            I32Const(2),
            Else,
            LocalGet(12),
            I32Const(18),
            I32Sub,
            End,
            LocalGet(13),
            LocalGet(10),
            I32Sub,
            I32Const(2),
            I32DivS,
            I32Const(16),
            I32Const(16),
            call!(COMP, "setBounds", "(IIII)V"),
            End,
            LocalGet(11),
            If(I),
            LocalGet(12),
            Else,
            I32Const(0),
            End,
            LocalSet(16),
        ]);
        for (button, _, enable) in t::BUTTONS.into_iter().rev() {
            flag!(enable);
            if button != "closeButton" {
                c.extend([LocalGet(9), I32Const(0), I32LtS, I32And]);
            }
            c.extend([If(E), LocalGet(8), If(I)]);
            spacing!(button);
            c.extend([Else, I32Const(2), End, LocalSet(17)]);
            if button == "closeButton" {
                c.extend([
                    LocalGet(9),
                    I32Const(0),
                    I32GeS,
                    If(E),
                    LocalGet(14),
                    I32Const(2),
                    I32Add,
                    LocalSet(14),
                    LocalGet(13),
                    I32Const(4),
                    I32Sub,
                    LocalSet(15),
                    End,
                ]);
            }
            c.extend([
                LocalGet(16),
                LocalGet(11),
                If(I),
                I32Const(0),
                LocalGet(17),
                I32Sub,
                LocalGet(14),
                I32Sub,
                Else,
                LocalGet(17),
                End,
                I32Add,
                LocalSet(16),
            ]);
            get!(button, t::BUTTON_REF);
            c.extend([
                LocalGet(16),
                LocalGet(8),
                If(I),
                I32Const(2),
                Else,
                LocalGet(13),
                LocalGet(15),
                I32Sub,
                I32Const(2),
                I32DivS,
                End,
                LocalGet(14),
                LocalGet(8),
                If(I),
                LocalGet(15),
                Else,
                I32Const(14),
                End,
                call!(COMP, "setBounds", "(IIII)V"),
                LocalGet(11),
                I32Eqz,
                If(E),
                LocalGet(16),
                LocalGet(14),
                I32Add,
                LocalSet(16),
                End,
                End,
            ]);
        }
    } else {
        choose!(8, 30, 22);
        c.push(LocalSet(12));
        for (button, _, enable) in t::BUTTONS {
            flag!(enable);
            c.extend([If(E), LocalGet(12), LocalGet(8), If(I)]);
            if button == "closeButton" {
                c.push(I32Const(21));
            } else {
                spacing!(button);
                c.extend([I32Const(16), I32Add]);
            }
            c.extend([Else, I32Const(19), End, I32Add, LocalSet(12), End]);
        }
        c.extend([
            LocalGet(3),
            LocalGet(2),
            call!(COMP, "getFont", "()Ljava/awt/Font;"),
            call!(
                FRAME,
                "getFontMetrics",
                "(Ljava/awt/Font;)Ljava/awt/FontMetrics;"
            ),
            LocalSet(5),
            LocalGet(3),
            call!(FRAME, "getTitle", GET_TEXT),
            LocalTee(6),
            RefIsNull,
            I32Eqz,
            If(E),
            LocalGet(5),
            LocalGet(6),
            call!(FM, "stringWidth", "(Ljava/lang/String;)I"),
            LocalSet(14),
        ]);
        choose!(8, 2, 3);
        c.extend([
            LocalSet(15),
            LocalGet(6),
            call!(STRING, "length", "()I"),
            LocalGet(15),
            I32GtS,
            If(E),
            LocalGet(5),
            LocalGet(6),
            I32Const(0),
            LocalGet(15),
            call!(STRING, "substring", "(II)Ljava/lang/String;"),
            Call(l.string_literal(&[46, 46, 46]).1),
            call!(STRING, "concat", "(Ljava/lang/String;)Ljava/lang/String;"),
            call!(FM, "stringWidth", "(Ljava/lang/String;)I"),
            LocalTee(16),
            LocalGet(14),
            I32LtS,
            If(E),
            LocalGet(16),
            LocalSet(14),
            End,
            End,
            LocalGet(12),
            LocalGet(14),
            I32Add,
            LocalSet(12),
            End,
            LocalGet(9),
            I32Const(0),
            I32GeS,
            If(E),
            LocalGet(9),
            LocalSet(13),
            Else,
            LocalGet(5),
            call!(FM, "getHeight", "()I"),
        ]);
        choose!(8, 7, 2);
        c.extend([
            I32Add,
            LocalSet(13),
            LocalGet(10),
            I32Const(16),
            I32GtS,
            If(I),
            I32Const(16),
            Else,
            LocalGet(10),
            End,
        ]);
        choose!(8, 5, 2);
        c.extend([
            I32Add,
            LocalTee(14),
            LocalGet(13),
            I32GtS,
            If(E),
            LocalGet(14),
            LocalSet(13),
            End,
            End,
        ]);
        let ty = l.allocate(class, DIM)?;
        let ctor = l
            .construct(class, &method(DIM, "<init>", "(II)V"), ty, ty)?
            .context("title size")?;
        c.extend([
            l.new_object(ty),
            LocalTee(7),
            LocalGet(12),
            LocalGet(13),
            Call(ctor),
            LocalGet(7),
        ]);
    }
    let mut locals = vec![PAYLOAD; 6];
    locals.extend([INT; 10]);
    c.push(End);
    Ok(Body::new(locals, c))
}
