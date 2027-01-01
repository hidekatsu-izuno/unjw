//! A header baseline takes precedence over the viewport. A scrolling view
//! can contribute a baseline only when it has a constant ascent.
use super::*;
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let simple = m.name == "getBaselineResizeBehavior";
    let ty = Builtin::Desktop(crate::wasm::bytecode::desktop::Class::BaselineResizeBehavior);
    let ascent = l.object_constant(ty, "CONSTANT_ASCENT").index;
    let mut locals = vec![];
    c.extend([LocalGet(0), LocalGet(1)]);
    if !simple {
        c.extend([LocalGet(2), LocalGet(3)]);
    }
    c.extend([
        Call(
            l.special_call(class, &method(laf::UI, &m.name, &m.descriptor), false)?
                .0,
        ),
        Drop,
    ]);
    if simple {
        c.extend([GlobalGet(ascent), End]);
        return Ok(Body::new(locals, c));
    }
    locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, I, I]);
    let ins = l.classes.load("java/awt/Insets")?;
    let dim = l.classes.load(DIM)?;
    macro_rules! call {
        ($t:expr,$key:expr,$d:expr) => {
            Call(
                l.virtual_call(class, &method($t, $key, $d), $t == BORDER)?
                    .0,
            )
        };
    }
    macro_rules! edge {
        ($key:expr) => {
            field(
                ins,
                read_slot(l, class, m, "java/awt/Insets", $key, "I")?,
                6,
                &mut c,
            )
        };
    }
    macro_rules! size {
        ($key:expr) => {
            field(dim, read_slot(l, class, m, DIM, $key, "I")?, 6, &mut c)
        };
    }
    macro_rules! inset {
        () => {{
            c.push(LocalGet(7));
            edge!("top");
            c.extend([I32Add, LocalSet(7)]);
            for (i, a, b) in [(2, "left", "right"), (3, "top", "bottom")] {
                c.push(LocalGet(i));
                edge!(a);
                c.push(I32Sub);
                edge!(b);
                c.extend([I32Sub, LocalSet(i)]);
            }
        }};
    }
    macro_rules! pane {
        () => {
            field(
                class,
                read_slot(l, class, m, s::BASIC, "scrollpane", s::PANE_TYPE)?,
                0,
                &mut c,
            )
        };
    }
    macro_rules! visible {
        ($i:expr) => {
            c.extend([
                LocalTee($i),
                RefIsNull,
                If(INT),
                I32Const(0),
                Else,
                LocalGet($i),
                call!(AWT, "isVisible", "()Z"),
                End,
                If(E),
            ])
        };
    }
    pane!();
    c.extend([call!(JC, "getInsets", "()Ljava/awt/Insets;"), LocalSet(6)]);
    inset!();
    pane!();
    c.push(call!(s::PANE, "getColumnHeader", s::GET_VIEWPORT));
    visible!(4);
    c.extend([LocalGet(4), call!(v::VIEW, "getView", v::GET_VIEW)]);
    visible!(5);
    c.extend([
        LocalGet(5),
        call!(AWT, "getPreferredSize", u::SIZE),
        LocalSet(6),
        LocalGet(5),
    ]);
    size!("width");
    size!("height");
    c.extend([
        call!(AWT, "getBaseline", "(II)I"),
        LocalTee(8),
        I32Const(0),
        I32GeS,
        If(E),
        LocalGet(7),
        LocalGet(8),
        I32Add,
        Return,
        End,
        End,
        LocalGet(4),
        call!(AWT, "getPreferredSize", u::SIZE),
        LocalSet(6),
        LocalGet(7),
    ]);
    size!("height");
    c.extend([I32Add, LocalSet(7), LocalGet(3)]);
    size!("height");
    c.extend([I32Sub, LocalSet(3), End]);
    pane!();
    c.extend([
        call!(s::PANE, "getViewport", s::GET_VIEWPORT),
        LocalTee(4),
        RefIsNull,
        If(E),
        I32Const(-1),
        Return,
        End,
        LocalGet(4),
        call!(v::VIEW, "getView", v::GET_VIEW),
    ]);
    visible!(5);
    c.extend([
        LocalGet(5),
        call!(
            AWT,
            "getBaselineResizeBehavior",
            "()Ljava/awt/Component$BaselineResizeBehavior;"
        ),
        GlobalGet(ascent),
        RefEq,
        If(E),
    ]);
    pane!();
    c.extend([
        call!(s::PANE, "getViewportBorder", s::GET_BORDER),
        LocalTee(6),
        RefIsNull,
        I32Eqz,
        If(E),
        LocalGet(6),
    ]);
    pane!();
    c.extend([
        call!(
            BORDER,
            "getBorderInsets",
            "(Ljava/awt/Component;)Ljava/awt/Insets;"
        ),
        LocalSet(6),
    ]);
    inset!();
    c.push(End);
    for key in ["getWidth", "getHeight"] {
        c.extend([LocalGet(5), call!(AWT, key, "()I"), I32Const(0), I32GtS]);
    }
    c.extend([
        I32And,
        If(E),
        LocalGet(5),
        call!(AWT, "getMinimumSize", u::SIZE),
        LocalSet(6),
    ]);
    for (i, dim_name, key) in [(2, "width", "getWidth"), (3, "height", "getHeight")] {
        size!(dim_name);
        c.extend([LocalGet(5), call!(AWT, key, "()I")]);
        size!(dim_name);
        c.extend([
            LocalGet(5),
            call!(AWT, key, "()I"),
            I32GtS,
            Select,
            LocalSet(i),
        ]);
    }
    c.extend([
        End,
        LocalGet(2),
        I32Const(0),
        I32GtS,
        LocalGet(3),
        I32Const(0),
        I32GtS,
        I32And,
        If(E),
        LocalGet(5),
        LocalGet(2),
        LocalGet(3),
        call!(AWT, "getBaseline", "(II)I"),
        LocalTee(8),
        I32Const(0),
        I32GtS,
        If(E),
        LocalGet(7),
        LocalGet(8),
        I32Add,
        Return,
        End,
        End,
        End,
        End,
        I32Const(-1),
        End,
    ]);
    Ok(Body::new(locals, c))
}
