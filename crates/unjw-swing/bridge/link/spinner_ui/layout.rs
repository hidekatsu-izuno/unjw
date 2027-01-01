//! BasicSpinnerUI splits the arrows at the vertical midpoint of the
//! container. Insets of the arrow column may differ from the editor's.
use super::*;
pub(super) fn baseline<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let mut locals = vec![];
    let k = m.name.as_str();
    let simple = k == "getBaselineResizeBehavior";
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($o, $k, $d), false)?.0)
        };
    }
    macro_rules! sp {
        () => {
            field(
                class,
                read_slot(l, class, m, UI, "spinner", s::SPINNER_TYPE)?,
                0,
                &mut c,
            )
        };
    }
    c.extend([LocalGet(0), LocalGet(1)]);
    if !simple {
        c.extend([LocalGet(2), LocalGet(3)]);
    }
    c.extend([
        Call(
            l.special_call(class, &method(laf::UI, k, &m.descriptor), false)?
                .0,
        ),
        W::Drop,
    ]);
    if simple {
        sp!();
        c.extend([
            call!(SP, "getEditor", s::READ_EDITOR),
            call!(JC, k, "()Ljava/awt/Component$BaselineResizeBehavior;"),
        ]);
    } else {
        locals.extend([PAYLOAD, I]);
        sp!();
        c.extend([call!(JC, "getInsets", "()Ljava/awt/Insets;"), LocalSet(4)]);
        let it = l.classes.load(INS)?;
        macro_rules! edge {
            ($k:expr) => {
                field(it, read_slot(l, class, m, INS, $k, "I")?, 4, &mut c)
            };
        }
        for (i, a, b) in [(2, "left", "right"), (3, "top", "bottom")] {
            c.push(LocalGet(i));
            edge!(a);
            c.push(I32Sub);
            edge!(b);
            c.extend([
                I32Sub,
                LocalTee(i),
                I32Const(0),
                I32LtS,
                If(E),
                I32Const(-1),
                Return,
                End,
            ]);
        }
        sp!();
        c.extend([
            call!(SP, "getEditor", s::READ_EDITOR),
            LocalGet(2),
            LocalGet(3),
            call!(JC, k, "(II)I"),
            LocalTee(5),
            I32Const(0),
            I32GeS,
            If(BlockType::Result(I)),
            LocalGet(5),
        ]);
        edge!("top");
        c.extend([I32Add, Else, I32Const(-1), End]);
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let k = m.name.as_str();
    let mut locals = vec![];
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($o, $k, $d), false)?.0)
        };
    }
    macro_rules! part {
        ($key:expr) => {
            field(
                class,
                read_slot(l, class, m, m.class.as_str(), $key, u::CHILD)?,
                0,
                &mut c,
            )
        };
    }
    match k {
        "<init>" => {}
        "addLayoutComponent" | "removeLayoutComponent" => {
            let add = k == "addLayoutComponent";
            for (key, name) in u::PARTS {
                if add {
                    c.extend([
                        lit(l, name),
                        LocalGet(1),
                        call!("java/lang/String", "equals", "(Ljava/lang/Object;)Z"),
                    ]);
                } else {
                    part!(key);
                    c.extend([LocalGet(1), RefEq]);
                }
                c.extend([
                    If(E),
                    LocalGet(0),
                    cast(class),
                    if add { LocalGet(2) } else { RefNull(NULL_REF) },
                    store(class, slot(l, class, m, m.class.as_str(), key, u::CHILD)?),
                    Return,
                    End,
                ]);
            }
        }
        "minimumLayoutSize" => c.extend([
            LocalGet(0),
            LocalGet(1),
            call!(m.class.as_str(), "preferredLayoutSize", &m.descriptor),
        ]),
        "preferredLayoutSize" | "layoutContainer" => {
            // Insets, button insets, current child, preferred size, then dimensions.
            locals.extend([PAYLOAD; 4]);
            locals.extend([I; 8]);
            let ins = l.classes.load(INS)?;
            let dim = l.classes.load(DIM)?;
            macro_rules! edge {
                ($idx:expr,$k:expr) => {
                    field(ins, read_slot(l, class, m, INS, $k, "I")?, $idx, &mut c)
                };
            }
            macro_rules! size {
                ($k:expr) => {
                    field(dim, read_slot(l, class, m, DIM, $k, "I")?, 5, &mut c)
                };
            }
            macro_rules! pref {
                ($key:expr) => {{
                    part!($key);
                    c.extend([
                        LocalTee(4),
                        RefIsNull,
                        I32Eqz,
                        If(E),
                        LocalGet(4),
                        call!(AWT, "getPreferredSize", "()Ljava/awt/Dimension;"),
                        LocalSet(5),
                    ]);
                }};
            }
            c.extend([
                LocalGet(1),
                call!(CON, "getInsets", "()Ljava/awt/Insets;"),
                LocalSet(2),
            ]);
            for key in ["nextButton", "previousButton"] {
                pref!(key);
                size!("width");
                c.extend([
                    LocalTee(7),
                    LocalGet(6),
                    I32GtS,
                    If(E),
                    LocalGet(7),
                    LocalSet(6),
                    End,
                    End,
                ]);
            }
            if k == "preferredLayoutSize" {
                let id = l.allocate(class, DIM)?;
                let init = l
                    .construct(class, &method(DIM, "<init>", "(II)V"), id, id)?
                    .context("spinner dimensions")?;
                pref!("editor");
                size!("width");
                c.extend([LocalGet(6), I32Add, LocalSet(6)]);
                size!("height");
                c.extend([
                    I32Const(1),
                    I32Add,
                    I32Const(2),
                    I32DivS,
                    I32Const(2),
                    I32Mul,
                    LocalSet(8),
                    End,
                    l.new_object(id),
                    LocalTee(4),
                    LocalGet(6),
                ]);
                edge!(2, "left");
                c.push(I32Add);
                edge!(2, "right");
                c.extend([I32Add, LocalGet(8)]);
                edge!(2, "top");
                c.push(I32Add);
                edge!(2, "bottom");
                c.extend([I32Add, Call(init), LocalGet(4)]);
            } else {
                c.extend([
                    LocalGet(1),
                    call!(AWT, "getWidth", "()I"),
                    LocalSet(7),
                    LocalGet(1),
                    call!(AWT, "getHeight", "()I"),
                    LocalSet(8),
                    LocalGet(2),
                    LocalSet(3),
                ]);
                if m.class == u::HANDLER {
                    part!("nextButton");
                    c.push(RefIsNull);
                    part!("previousButton");
                    c.extend([
                        RefIsNull,
                        I32And,
                        I32Eqz,
                        If(E),
                        lit(l, "Spinner.arrowButtonInsets"),
                        Call(l.call(
                            class,
                            &method(
                                MANAGER,
                                "getInsets",
                                "(Ljava/lang/Object;)Ljava/awt/Insets;",
                            ),
                            false,
                        )?),
                        LocalTee(3),
                        RefIsNull,
                        If(E),
                        LocalGet(2),
                        LocalSet(3),
                        End,
                        End,
                    ]);
                }
                c.extend([
                    LocalGet(1),
                    call!(
                        AWT,
                        "getComponentOrientation",
                        "()Ljava/awt/ComponentOrientation;"
                    ),
                    call!("java/awt/ComponentOrientation", "isLeftToRight", "()Z"),
                    If(E),
                ]);
                edge!(2, "left");
                c.extend([LocalSet(9), LocalGet(7), LocalGet(6), I32Sub]);
                edge!(3, "right");
                c.extend([
                    I32Sub,
                    LocalTee(10),
                    LocalGet(9),
                    I32Sub,
                    LocalSet(11),
                    Else,
                ]);
                edge!(3, "left");
                c.extend([
                    LocalTee(10),
                    LocalGet(6),
                    I32Add,
                    LocalSet(9),
                    LocalGet(7),
                    LocalGet(9),
                    I32Sub,
                ]);
                edge!(2, "right");
                c.extend([I32Sub, LocalSet(11), End]);
                if m.class == u::SYNTH_LAYOUT {
                    edge!(2, "top");
                    c.push(LocalGet(8));
                    edge!(2, "top");
                    c.push(I32Sub);
                    edge!(2, "bottom");
                    c.extend([I32Sub, I32Const(2), I32DivS, I32Add, LocalSet(12)]);
                } else {
                    c.extend([
                        LocalGet(8),
                        I32Const(2),
                        I32DivS,
                        LocalGet(8),
                        I32Const(2),
                        I32RemS,
                        I32Add,
                        LocalSet(12),
                    ]);
                }
                for key in ["editor", "nextButton", "previousButton"] {
                    part!(key);
                    c.extend([LocalTee(4), RefIsNull, I32Eqz, If(E), LocalGet(4)]);
                    match key {
                        "editor" => {
                            c.push(LocalGet(9));
                            edge!(2, "top");
                            c.extend([LocalGet(11), LocalGet(8)]);
                            edge!(2, "top");
                            c.push(I32Sub);
                            edge!(2, "bottom");
                        }
                        "nextButton" => {
                            c.push(LocalGet(10));
                            edge!(3, "top");
                            c.extend([LocalGet(6), LocalGet(12)]);
                            edge!(3, "top");
                        }
                        _ => {
                            c.extend([
                                LocalGet(10),
                                LocalGet(12),
                                LocalGet(6),
                                LocalGet(8),
                                LocalGet(12),
                                I32Sub,
                            ]);
                            edge!(3, "bottom");
                        }
                    }
                    c.extend([I32Sub, call!(AWT, "setBounds", "(IIII)V"), End]);
                }
            }
        }
        _ => bail!("unknown spinner layout {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
