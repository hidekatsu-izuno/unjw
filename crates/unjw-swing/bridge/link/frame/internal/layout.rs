//! The root pane occupies the space left by all four frame decorations.
use super::*;
const INS: &str = "java/awt/Insets";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let k = m.name.as_str();
    let mut c = vec![];
    nonnull(0, l, &mut c);
    if matches!(k, "addLayoutComponent" | "removeLayoutComponent") {
        c.push(End);
        return Ok(Body::new(vec![], c));
    }
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    let basic = l.classes.load(s::BASIC)?;
    let ins = l.classes.load(INS)?;
    let dim = l.classes.load(DIM)?;
    macro_rules! side {
        ($k:expr) => {
            field(ins, read_slot(l, class, m, INS, $k, "I")?, 4, &mut c)
        };
    }
    macro_rules! size {
        ($k:expr) => {
            field(dim, read_slot(l, class, m, DIM, $k, "I")?, 6, &mut c)
        };
    }
    macro_rules! pane {
        ($s:expr) => {
            c.extend([
                LocalGet(2),
                call!(s::BASIC, &format!("get{}Pane", $s), s::READ_PANE),
                LocalSet(5),
            ])
        };
    }
    macro_rules! bounds {
        () => {
            c.push(call!(COMP, "setBounds", "(IIII)V"))
        };
    }
    field(
        class,
        read_slot(l, class, m, s::LAYOUT, "this$0", s::TYPE)?,
        0,
        &mut c,
    );
    c.push(LocalSet(2));
    field(
        basic,
        read_slot(l, class, m, s::BASIC, "frame", desk::TYPE)?,
        2,
        &mut c,
    );
    c.extend([
        LocalTee(3),
        call!(FRAME, "getInsets", "()Ljava/awt/Insets;"),
        LocalSet(4),
    ]);
    if k == "layoutContainer" {
        side!("left");
        c.push(LocalSet(7));
        side!("top");
        c.push(LocalSet(8));
        for (i, attr, side) in [(9, "getWidth", "right"), (10, "getHeight", "bottom")] {
            c.extend([
                LocalGet(3),
                call!(FRAME, attr, "()I"),
                LocalGet(i - 2),
                I32Sub,
            ]);
            side!(side);
            c.extend([I32Sub, LocalSet(i)]);
        }
        for name in ["North", "South", "West", "East"] {
            pane!(name);
            c.extend([
                LocalGet(5),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(5),
                call!(COMP, "getPreferredSize", SIZE),
                LocalSet(6),
            ]);
            match name {
                "North" => {
                    c.extend([
                        Call(
                            l.string_literal(
                                &"InternalFrame.layoutTitlePaneAtOrigin"
                                    .encode_utf16()
                                    .collect::<Vec<_>>(),
                            )
                            .1,
                        ),
                        Call(l.call(
                            class,
                            &method(laf::MANAGER, "getBoolean", "(Ljava/lang/Object;)Z"),
                            false,
                        )?),
                        If(E),
                        LocalGet(10),
                        LocalGet(8),
                        I32Add,
                        LocalSet(10),
                        I32Const(0),
                        LocalSet(8),
                        LocalGet(5),
                        I32Const(0),
                        I32Const(0),
                        LocalGet(3),
                        call!(FRAME, "getWidth", "()I"),
                    ]);
                    size!("height");
                    bounds!();
                    c.extend([Else, LocalGet(5), LocalGet(7), LocalGet(8), LocalGet(9)]);
                    size!("height");
                    bounds!();
                    c.extend([End, LocalGet(8)]);
                    size!("height");
                    c.extend([I32Add, LocalSet(8)]);
                }
                "South" => {
                    c.extend([LocalGet(5), LocalGet(7), LocalGet(8), LocalGet(10), I32Add]);
                    size!("height");
                    c.extend([I32Sub, LocalGet(9)]);
                    size!("height");
                    bounds!();
                }
                "West" => {
                    c.extend([LocalGet(5), LocalGet(7), LocalGet(8)]);
                    size!("width");
                    c.push(LocalGet(10));
                    bounds!();
                    c.push(LocalGet(7));
                    size!("width");
                    c.extend([I32Add, LocalSet(7)]);
                }
                _ => {
                    c.extend([LocalGet(5), LocalGet(9)]);
                    size!("width");
                    c.extend([I32Sub, LocalGet(8)]);
                    size!("width");
                    c.push(LocalGet(10));
                    bounds!();
                }
            }
            let (axis, i) = if matches!(name, "West" | "East") {
                ("width", 9)
            } else {
                ("height", 10)
            };
            c.push(LocalGet(i));
            size!(axis);
            c.extend([I32Sub, LocalSet(i), End]);
        }
        c.extend([
            LocalGet(3),
            call!(FRAME, "getRootPane", "()Ljavax/swing/JRootPane;"),
            LocalTee(5),
            RefIsNull,
            I32Eqz,
            If(E),
            LocalGet(5),
            LocalGet(7),
            LocalGet(8),
            LocalGet(9),
            LocalGet(10),
        ]);
        bounds!();
        c.push(End);
    } else {
        if k == "minimumLayoutSize" {
            pane!("North");
            c.push(LocalGet(5));
            let ty = l.classes.load(t::TITLE)?;
            l.type_test(ty, &mut c);
            c.extend([
                If(E),
                LocalGet(5),
                call!(COMP, "getMinimumSize", SIZE),
                LocalSet(6),
            ]);
        } else {
            c.extend([
                LocalGet(3),
                call!(FRAME, "getRootPane", "()Ljavax/swing/JRootPane;"),
                call!(COMP, "getPreferredSize", SIZE),
                LocalSet(6),
            ]);
        }
        size!("width");
        c.push(LocalSet(9));
        size!("height");
        c.push(LocalSet(10));
        if k == "minimumLayoutSize" {
            c.push(End);
        }
        for (i, a, b) in [(9, "left", "right"), (10, "top", "bottom")] {
            c.push(LocalGet(i));
            side!(a);
            c.push(I32Add);
            side!(b);
            c.extend([I32Add, LocalSet(i)]);
        }
        if k == "preferredLayoutSize" {
            for name in ["North", "South", "East", "West"] {
                pane!(name);
                c.extend([
                    LocalGet(5),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(5),
                    call!(COMP, "getPreferredSize", SIZE),
                    LocalSet(6),
                ]);
                for (field, i) in [("width", 9), ("height", 10)] {
                    size!(field);
                    if (i == 9) == matches!(name, "North" | "South") {
                        c.extend([LocalGet(i), I32GtS, If(E)]);
                        size!(field);
                        c.extend([LocalSet(i), End]);
                    } else {
                        c.extend([LocalGet(i), I32Add, LocalSet(i)]);
                    }
                }
                c.push(End);
            }
        }
        let ty = l.allocate(class, DIM)?;
        let ctor = l
            .construct(class, &method(DIM, "<init>", "(II)V"), ty, ty)?
            .context("frame layout dimension")?;
        c.extend([
            l.new_object(ty),
            LocalTee(6),
            LocalGet(9),
            LocalGet(10),
            Call(ctor),
            LocalGet(6),
        ]);
    }
    c.push(End);
    Ok(Body::new(
        vec![
            PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, INT, INT, INT, INT,
        ],
        c,
    ))
}
