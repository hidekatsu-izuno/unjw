use super::*;
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let mut locals = vec![];
    let paint = m.name == "paintBorder";
    let pane = if paint { 7 } else { 2 };
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    if m.name == "isBorderOpaque" {
        c.extend([I32Const(1), End]);
        return Ok(Body::new(locals, c));
    }
    locals.extend([PAYLOAD, I, PAYLOAD]);
    c.extend([
        Block(E),
        LocalGet(1),
        RefTestNonNull(HeapType::Concrete(l.classes.load(split_ui::DIVIDER)?)),
        I32Eqz,
        BrIf(0),
        LocalGet(1),
        call!(
            split_ui::DIVIDER,
            "getBasicSplitPaneUI",
            "()Ljavax/swing/plaf/basic/BasicSplitPaneUI;"
        ),
        LocalTee(pane),
        RefIsNull,
        BrIf(0),
        LocalGet(pane),
        call!(split_ui::BASIC, "getSplitPane", split_ui::GET_PANE),
        LocalTee(pane),
        RefIsNull,
        BrIf(0),
        LocalGet(pane),
        call!(split_ui::PANE, "getOrientation", "()I"),
        LocalSet(pane + 1),
    ]);
    if paint {
        c.extend([
            LocalGet(2),
            LocalGet(1),
            call!(AWT, "getBackground", "()Ljava/awt/Color;"),
            call!(G, "setColor", "(Ljava/awt/Color;)V"),
            LocalGet(2),
            LocalGet(3),
            LocalGet(4),
            LocalGet(5),
            I32Const(1),
            I32Sub,
            LocalGet(6),
            I32Const(1),
            I32Sub,
            call!(G, "drawRect", "(IIII)V"),
        ]);
        for (getter, key, end) in [
            ("getLeftComponent", "highlight", false),
            ("getRightComponent", "shadow", true),
        ] {
            c.extend([
                LocalGet(pane),
                call!(split_ui::PANE, getter, split_ui::GET),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(2),
            ]);
            field(
                class,
                read_slot(l, class, m, b::DIVIDER, key, COLOR)?,
                0,
                &mut c,
            );
            c.extend([
                call!(G, "setColor", "(Ljava/awt/Color;)V"),
                LocalGet(pane + 1),
                If(E),
            ]);
            for horizontal in [true, false] {
                c.push(LocalGet(2));
                for (x, d) in [
                    (true, "getWidth"),
                    (false, "getHeight"),
                    (true, "getWidth"),
                    (false, "getHeight"),
                ]
                .into_iter()
                .enumerate()
                {
                    if horizontal == d.0 && end {
                        c.extend([LocalGet(1), call!(AWT, d.1, "()I"), I32Const(1), I32Sub]);
                    } else if horizontal != d.0 && x >= 2 {
                        c.extend([LocalGet(1), call!(AWT, d.1, "()I")]);
                    } else {
                        c.push(I32Const(0));
                    }
                }
                c.push(call!(G, "drawLine", "(IIII)V"));
                if horizontal {
                    c.push(Else);
                }
            }
            c.extend([End, End]);
        }
        c.push(End);
    } else {
        let t = l.allocate(class, INSETS)?;
        let init = l
            .construct(class, &method(INSETS, "<init>", "(IIII)V"), t, t)?
            .context("divider insets")?;
        c.extend([l.new_object(t), LocalTee(4)]);
        for i in 0..4 {
            c.push(LocalGet(3));
            if i % 2 == 0 {
                c.push(I32Eqz);
            }
        }
        c.extend([
            Call(init),
            LocalGet(4),
            Return,
            End,
            l.new_object(t),
            LocalTee(4),
            I32Const(1),
            I32Const(1),
            I32Const(1),
            I32Const(1),
            Call(init),
            LocalGet(4),
        ]);
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
