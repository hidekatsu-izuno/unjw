//! Respect custom renderers, editor sizing, component orientation and UI insets.
use super::*;
const INT: ValType = ValType::I32;
const I: BlockType = BlockType::Result(INT);
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let key = m.name.as_str();
    let n = m.class.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    let basic = l.classes.load(BASIC)?;
    let dim = l.classes.load(DIM)?;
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
        ($i:expr,$k:expr,$t:expr) => {
            field(basic, read_slot(l, class, m, BASIC, $k, $t)?, $i, &mut c)
        };
    }
    macro_rules! side {
        ($i:expr,$k:expr) => {
            field(ins, read_slot(l, class, m, INS, $k, "I")?, $i, &mut c)
        };
    }
    macro_rules! axis {
        ($i:expr,$k:expr) => {
            field(dim, read_slot(l, class, m, DIM, $k, "I")?, $i, &mut c)
        };
    }
    macro_rules! size {
        ($i:expr,$w:expr,$h:expr) => {{
            let ty = l.allocate(class, DIM)?;
            let ctor = l
                .construct(class, &method(DIM, "<init>", "(II)V"), ty, ty)?
                .context("combo size")?;
            c.extend([
                l.new_object(ty),
                LocalTee($i),
                $w,
                $h,
                Call(ctor),
                LocalGet($i),
            ]);
        }};
    }
    match key {
        "getBaseline" if n == METAL => {
            use unjw_swing::api::metal_theme;
            locals.push(INT);
            c.push(Call(l.call(
                class,
                &method(laf::METAL, "getCurrentTheme", metal_theme::CURRENT),
                false,
            )?));
            let ocean = l.classes.load(metal_theme::OCEAN)?;
            l.type_test(ocean, &mut c);
            c.extend([
                LocalGet(3),
                I32Const(4),
                I32GeS,
                I32And,
                If(I),
                I32Const(2),
                Else,
                I32Const(0),
                End,
                LocalSet(4),
            ]);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                LocalGet(4),
                I32Const(2),
                I32Mul,
                I32Sub,
                Call(
                    l.special_call(class, &method(BASIC, key, &m.descriptor), false)?
                        .0,
                ),
                LocalTee(3),
                I32Const(0),
                I32GeS,
                If(I),
                LocalGet(3),
                LocalGet(4),
                I32Add,
                Else,
                LocalGet(3),
                End,
            ]);
        }
        "getInsets" => {
            get!(0, "comboBox", BOX_TYPE);
            c.push(call!(BOX, "getInsets", "()Ljava/awt/Insets;"));
        }
        "getPreferredSize" => c.extend([
            LocalGet(0),
            LocalGet(1),
            call!(BASIC, "getMinimumSize", &m.descriptor),
        ]),
        "getMaximumSize" => {
            locals.push(PAYLOAD);
            size!(2, I32Const(32767), I32Const(32767));
        }
        "preferredLayoutSize" | "minimumLayoutSize" => c.extend([
            LocalGet(1),
            call!(
                BOX,
                if key == "preferredLayoutSize" {
                    "getPreferredSize"
                } else {
                    "getMinimumSize"
                },
                spec::SIZE
            ),
        ]),
        "layoutContainer" if n == spec::METAL_LAYOUT => {
            field(
                class,
                read_slot(l, class, m, n, "this$0", spec::METAL_TYPE)?,
                0,
                &mut c,
            );
            c.extend([
                LocalGet(1),
                LocalGet(0),
                call!(METAL, "layoutComboBox", spec::METAL_LAYOUT_ARG),
            ]);
        }
        "superLayout" => c.extend([
            LocalGet(0),
            LocalGet(1),
            Call(
                l.special_call(
                    class,
                    &method(spec::LAYOUT, "layoutContainer", spec::LAYOUT_ARG),
                    false,
                )?
                .0,
            ),
        ]),
        "rectangleForCurrentValue" | "layoutContainer" | "layoutComboBox" => {
            let rect = key == "rectangleForCurrentValue";
            let start = if rect {
                1
            } else if key == "layoutContainer" {
                2
            } else {
                3
            };
            locals.extend(vec![PAYLOAD; 9 - start]);
            locals.extend([INT, INT, INT]);
            if n == spec::LAYOUT {
                field(
                    class,
                    read_slot(l, class, m, n, "this$0", spec::BASIC_TYPE)?,
                    0,
                    &mut c,
                );
            } else {
                c.push(LocalGet(0));
            }
            c.push(LocalSet(3));
            get!(3, "comboBox", BOX_TYPE);
            c.extend([
                LocalTee(4),
                call!(
                    BOX,
                    "getComponentOrientation",
                    "()Ljava/awt/ComponentOrientation;"
                ),
                call!("java/awt/ComponentOrientation", "isLeftToRight", "()Z"),
                LocalSet(9),
                LocalGet(3),
                call!(BASIC, "getInsets", "()Ljava/awt/Insets;"),
                LocalSet(5),
                LocalGet(4),
                call!(BOX, "getHeight", "()I"),
            ]);
            side!(5, "top");
            c.push(I32Sub);
            side!(5, "bottom");
            c.extend([I32Sub, LocalTee(10), LocalSet(11)]);
            get!(3, "arrowButton", spec::ARROW);
            c.extend([LocalTee(6), RefIsNull, I32Eqz, If(EMPTY)]);
            if rect {
                c.extend([
                    LocalGet(6),
                    call!(PUSH, "getWidth", "()I"),
                    LocalSet(11),
                    End,
                ]);
                let ty = l.allocate(class, RECT)?;
                let ctor = l
                    .construct(class, &method(RECT, "<init>", "(IIII)V"), ty, ty)?
                    .context("combo value bounds")?;
                c.extend([l.new_object(ty), LocalTee(8)]);
                side!(5, "left");
                c.extend([
                    LocalGet(9),
                    If(I),
                    I32Const(0),
                    Else,
                    LocalGet(11),
                    End,
                    I32Add,
                ]);
                side!(5, "top");
                c.extend([LocalGet(4), call!(BOX, "getWidth", "()I")]);
                side!(5, "left");
                c.push(I32Sub);
                side!(5, "right");
                c.extend([
                    I32Sub,
                    LocalGet(11),
                    I32Sub,
                    LocalGet(10),
                    Call(ctor),
                    LocalGet(8),
                ]);
            } else {
                if n == METAL {
                    c.extend([
                        LocalGet(6),
                        call!(PUSH, "getMinimumSize", spec::SIZE),
                        LocalSet(7),
                    ]);
                    axis!(7, "width");
                    c.push(LocalSet(11));
                } else {
                    get!(3, "squareButton", "Z");
                    c.extend([
                        I32Eqz,
                        If(EMPTY),
                        LocalGet(6),
                        call!(PUSH, "getInsets", "()Ljava/awt/Insets;"),
                        LocalSet(7),
                        LocalGet(6),
                        call!(PUSH, "getPreferredSize", spec::SIZE),
                        LocalSet(8),
                    ]);
                    axis!(8, "width");
                    side!(7, "left");
                    c.push(I32Add);
                    side!(7, "right");
                    c.extend([I32Add, LocalSet(11), End]);
                }
                c.extend([
                    LocalGet(6),
                    LocalGet(9),
                    If(I),
                    LocalGet(4),
                    call!(BOX, "getWidth", "()I"),
                ]);
                side!(5, "right");
                c.extend([I32Sub, LocalGet(11), I32Sub, Else]);
                side!(5, "left");
                c.push(End);
                side!(5, "top");
                c.extend([
                    LocalGet(11),
                    LocalGet(10),
                    call!(PUSH, "setBounds", "(IIII)V"),
                    End,
                ]);
                get!(3, "editor", spec::COMP);
                c.extend([
                    LocalTee(8),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(8),
                    LocalGet(3),
                    call!(BASIC, "rectangleForCurrentValue", spec::RECT),
                    call!(AWT, "setBounds", "(Ljava/awt/Rectangle;)V"),
                    End,
                ]);
            }
        }
        "getMinimumSize" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, INT, INT]);
            get!(0, "cachedMinimumSize", spec::DIM);
            c.push(LocalSet(2));
            get!(0, "isMinimumSizeDirty", "Z");
            c.push(If(EMPTY));
            get!(0, "arrowButton", spec::ARROW);
            c.push(LocalSet(3));
            if n == METAL {
                c.extend([
                    LocalGet(3),
                    RefIsNull,
                    LocalGet(1),
                    call!(BOX, "isEditable", "()Z"),
                    I32Or,
                    If(EMPTY),
                    LocalGet(0),
                    LocalGet(1),
                    Call(
                        l.special_call(class, &method(BASIC, key, &m.descriptor), false)?
                            .0,
                    ),
                    LocalSet(4),
                ]);
                axis!(4, "width");
                c.push(LocalSet(7));
                axis!(4, "height");
                c.push(LocalSet(8));
                c.extend([
                    LocalGet(3),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(3),
                    call!(PUSH, "getMargin", "()Ljava/awt/Insets;"),
                    LocalTee(5),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                ]);
                for (i, a, b) in [(7, "left", "right"), (8, "top", "bottom")] {
                    c.push(LocalGet(i));
                    side!(5, a);
                    c.push(I32Add);
                    side!(5, b);
                    c.extend([I32Add, LocalSet(i)]);
                }
                c.extend([End, End, Else]);
            }
            c.extend([
                LocalGet(0),
                call!(BASIC, "getDisplaySize", spec::SIZE),
                LocalSet(4),
                LocalGet(0),
                call!(BASIC, "getInsets", "()Ljava/awt/Insets;"),
                LocalSet(5),
            ]);
            for (i, k, a, b) in [
                (7, "width", "left", "right"),
                (8, "height", "top", "bottom"),
            ] {
                axis!(4, k);
                side!(5, a);
                c.push(I32Add);
                side!(5, b);
                c.extend([I32Add, LocalSet(i)]);
            }
            if n == METAL {
                c.extend([
                    LocalGet(3),
                    call!(PUSH, "getInsets", "()Ljava/awt/Insets;"),
                    LocalSet(5),
                    LocalGet(3),
                    call!(PUSH, "getMinimumSize", spec::SIZE),
                    LocalSet(6),
                    LocalGet(7),
                ]);
                side!(5, "right");
                c.push(I32Add);
                axis!(6, "width");
                c.extend([I32Add, LocalSet(7), LocalGet(8)]);
                side!(5, "top");
                c.push(I32Add);
                side!(5, "bottom");
                c.extend([I32Add, LocalSet(8), End]);
            } else {
                c.push(LocalGet(7));
                get!(0, "squareButton", "Z");
                c.extend([If(I)]);
                axis!(4, "height");
                c.extend([
                    Else,
                    LocalGet(3),
                    call!(PUSH, "getPreferredSize", spec::SIZE),
                    LocalSet(6),
                ]);
                axis!(6, "width");
                c.extend([End, I32Add, LocalSet(7)]);
            }
            c.extend([
                LocalGet(2),
                LocalGet(7),
                LocalGet(8),
                call!(DIM, "setSize", "(II)V"),
                LocalGet(0),
                cast(basic),
                I32Const(0),
                store(basic, slot(l, class, m, BASIC, "isMinimumSizeDirty", "Z")?),
                End,
            ]);
            axis!(2, "width");
            c.push(LocalSet(7));
            axis!(2, "height");
            c.push(LocalSet(8));
            size!(6, LocalGet(7), LocalGet(8));
        }
        "getSizeForComponent" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            get!(0, "currentValuePane", spec::PANE);
            c.extend([
                LocalTee(2),
                LocalGet(1),
                call!(PANE, "add", "(Ljava/awt/Component;)Ljava/awt/Component;"),
                Drop,
                LocalGet(1),
            ]);
            get!(0, "comboBox", BOX_TYPE);
            c.extend([
                call!(BOX, "getFont", "()Ljava/awt/Font;"),
                call!(AWT, "setFont", "(Ljava/awt/Font;)V"),
                LocalGet(1),
                call!(AWT, "getPreferredSize", spec::SIZE),
                LocalSet(3),
                LocalGet(2),
                LocalGet(1),
                call!(PANE, "remove", "(Ljava/awt/Component;)V"),
                LocalGet(3),
            ]);
        }
        _ => return display(l, class, m),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}

fn display<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let key = m.name.as_str();
    let baseline = key == "getBaseline";
    let resize = key == "getBaselineResizeBehavior";
    let mut c = vec![];
    let mut locals = vec![
        PAYLOAD;
        11 - if baseline {
            4
        } else if resize {
            2
        } else {
            1
        }
    ];
    locals.extend([INT; 6]);
    nonnull(0, l, &mut c);
    let basic = l.classes.load(BASIC)?;
    let dim = l.classes.load(DIM)?;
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
            field(ins, read_slot(l, class, m, INS, $k, "I")?, 10, &mut c)
        };
    }
    macro_rules! axis {
        ($k:expr) => {
            field(dim, read_slot(l, class, m, DIM, $k, "I")?, 9, &mut c)
        };
    }
    macro_rules! render {
        () => {{
            c.push(LocalGet(5));
            get!("listBox", jlist::LTYPE);
            c.extend([
                LocalGet(6),
                I32Const(-1),
                I32Const(0),
                I32Const(0),
                call!(LIST_RENDER, "getListCellRendererComponent", RENDER),
                LocalSet(8),
            ]);
        }};
    }
    macro_rules! measure {
        () => {{
            render!();
            c.extend([
                LocalGet(0),
                LocalGet(8),
                call!(BASIC, "getSizeForComponent", spec::FOR_COMP),
                LocalSet(9),
            ]);
        }};
    }
    macro_rules! grow {
        () => {{
            for (k, i) in [("width", 11), ("height", 12)] {
                axis!(k);
                c.extend([
                    LocalTee(15),
                    LocalGet(i),
                    I32GtS,
                    If(EMPTY),
                    LocalGet(15),
                    LocalSet(i),
                    End,
                ]);
            }
        }};
    }
    if m.class == METAL {
        c.extend([
            LocalGet(3),
            I32Const(4),
            I32GeS,
            LocalSet(11),
            LocalGet(0),
            LocalGet(1),
            LocalGet(2),
            LocalGet(3),
            LocalGet(11),
            I32Const(4),
            I32Mul,
            I32Sub,
            Call(
                l.special_call(class, &method(BASIC, key, &m.descriptor), false)?
                    .0,
            ),
            LocalTee(12),
            I32Const(0),
            I32GeS,
            LocalGet(11),
            I32And,
            If(I),
            LocalGet(12),
            I32Const(2),
            I32Add,
            Else,
            LocalGet(12),
            End,
            End,
        ]);
        return Ok(Body::new(locals, c));
    }
    get!("comboBox", BOX_TYPE);
    c.push(LocalSet(4));
    if key == "getDefaultSize" {
        c.push(RefNull(NULL_REF));
    } else {
        c.extend([
            LocalGet(4),
            call!(BOX, "getRenderer", "()Ljavax/swing/ListCellRenderer;"),
        ]);
    }
    let ty = l.allocate(class, jlist::RENDERER)?;
    let ctor = l
        .construct(class, &method(jlist::RENDERER, "<init>", "()V"), ty, ty)?
        .context("fallback renderer")?;
    c.extend([
        LocalTee(5),
        RefIsNull,
        If(EMPTY),
        l.new_object(ty),
        LocalTee(5),
        Call(ctor),
        End,
    ]);
    if key == "getDefaultSize" {
        c.extend([Call(l.string_literal(&[32]).1), LocalSet(6)]);
        measure!();
        c.extend([LocalGet(9), End]);
        return Ok(Body::new(locals, c));
    }
    c.extend([
        LocalGet(4),
        call!(BOX, "getPrototypeDisplayValue", GET),
        LocalSet(6),
        LocalGet(4),
        call!(BOX, "getItemCount", "()I"),
        LocalSet(13),
    ]);
    if baseline || resize {
        c.extend((0..if baseline { 4 } else { 2 }).map(LocalGet));
        c.extend([Call(
            l.special_call(class, &method(laf::UI, key, &m.descriptor), false)?
                .0,
        )]);
        if resize {
            c.push(LocalSet(7));
        } else {
            c.push(Drop);
        }
        c.extend([
            LocalGet(0),
            call!(BASIC, "getDisplaySize", spec::SIZE),
            Drop,
            LocalGet(4),
            call!(BOX, "isEditable", "()Z"),
            If(EMPTY),
        ]);
        get!("editor", spec::COMP);
        c.extend([LocalSet(8), Else]);
        get!("sameBaseline", "Z");
        c.extend([
            I32Eqz,
            If(EMPTY),
            if resize { LocalGet(7) } else { I32Const(-1) },
            Return,
            End,
        ]);
        c.extend([
            LocalGet(6),
            RefIsNull,
            LocalGet(13),
            I32Const(0),
            I32GtS,
            I32And,
            If(EMPTY),
            LocalGet(4),
            I32Const(0),
            call!(BOX, "getItemAt", AT),
            LocalSet(6),
            End,
        ]);
        if resize {
            c.extend([LocalGet(6), RefIsNull, If(EMPTY), LocalGet(7), Return, End]);
        }
        render!();
        c.extend([
            LocalGet(8),
            LocalGet(4),
            call!(BOX, "getFont", "()Ljava/awt/Font;"),
            call!(AWT, "setFont", "(Ljava/awt/Font;)V"),
            End,
        ]);
        if resize {
            c.extend([
                LocalGet(8),
                call!(AWT, key, "()Ljava/awt/Component$BaselineResizeBehavior;"),
            ]);
        } else {
            c.extend([
                LocalGet(1),
                call!(COMPONENT, "getInsets", "()Ljava/awt/Insets;"),
                LocalSet(10),
                LocalGet(3),
            ]);
            side!("top");
            c.push(I32Sub);
            side!("bottom");
            c.extend([
                I32Sub,
                LocalTee(11),
                I32Const(0),
                I32LtS,
                If(EMPTY),
                I32Const(0),
                LocalSet(11),
                End,
                LocalGet(8),
                LocalGet(2),
                LocalGet(11),
                call!(AWT, key, "(II)I"),
                LocalTee(12),
                I32Const(0),
                I32GtS,
                If(I),
                LocalGet(12),
            ]);
            side!("top");
            c.extend([I32Add, Else, LocalGet(12), End]);
        }
    } else {
        let same = slot(l, class, m, BASIC, "sameBaseline", "Z")?;
        c.extend([
            LocalGet(0),
            cast(basic),
            I32Const(1),
            store(basic, same),
            I32Const(-1),
            LocalSet(16),
            LocalGet(6),
            RefIsNull,
            If(EMPTY),
            LocalGet(13),
            I32Eqz,
            If(EMPTY),
            LocalGet(0),
            call!(BASIC, "getDefaultSize", spec::SIZE),
            LocalSet(9),
        ]);
        grow!();
        c.extend([
            LocalGet(4),
            call!(BOX, "isEditable", "()Z"),
            If(EMPTY),
            I32Const(100),
            LocalSet(11),
            End,
            Else,
            Block(EMPTY),
            Loop(EMPTY),
            LocalGet(14),
            LocalGet(13),
            I32GeS,
            BrIf(1),
            LocalGet(4),
            LocalGet(14),
            call!(BOX, "getItemAt", AT),
            LocalSet(6),
        ]);
        measure!();
        grow!();
        get!("sameBaseline", "Z");
        c.extend([
            LocalGet(6),
            RefIsNull,
            I32Eqz,
            I32And,
            Call(l.string_literal(&[]).1),
            LocalGet(6),
            call!(STR, "equals", "(Ljava/lang/Object;)Z"),
            I32Eqz,
            I32And,
            If(EMPTY),
            LocalGet(8),
        ]);
        axis!("width");
        axis!("height");
        c.extend([
            call!(AWT, "getBaseline", "(II)I"),
            LocalTee(15),
            I32Const(-1),
            I32Eq,
            LocalGet(16),
            I32Const(-1),
            I32Ne,
            LocalGet(16),
            LocalGet(15),
            I32Ne,
            I32And,
            I32Or,
            If(EMPTY),
            LocalGet(0),
            cast(basic),
            I32Const(0),
            store(basic, same),
            End,
            LocalGet(15),
            LocalSet(16),
            End,
            LocalGet(14),
            I32Const(1),
            I32Add,
            LocalSet(14),
            Br(0),
            End,
            End,
            End,
            Else,
        ]);
        measure!();
        grow!();
        c.push(End);
        get!("editor", spec::COMP);
        c.extend([
            LocalTee(8),
            RefIsNull,
            I32Eqz,
            If(EMPTY),
            LocalGet(8),
            call!(AWT, "getPreferredSize", spec::SIZE),
            LocalSet(9),
        ]);
        grow!();
        c.push(End);
        get!("padding", spec::INSETS);
        c.extend([LocalTee(10), RefIsNull, I32Eqz, If(EMPTY)]);
        for (i, a, b) in [(11, "left", "right"), (12, "top", "bottom")] {
            c.push(LocalGet(i));
            side!(a);
            c.push(I32Add);
            side!(b);
            c.extend([I32Add, LocalSet(i)]);
        }
        let ty = l.allocate(class, DIM)?;
        let ctor = l
            .construct(class, &method(DIM, "<init>", "(II)V"), ty, ty)?
            .context("display size")?;
        c.extend([
            End,
            l.new_object(ty),
            LocalTee(9),
            LocalGet(11),
            LocalGet(12),
            Call(ctor),
            LocalGet(9),
        ]);
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
