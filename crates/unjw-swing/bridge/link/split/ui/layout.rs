//! Keep layout-manager slots in left, right, divider order independent of AWT z-order.
use super::*;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    ops!(l, class, m, n, c);
    nonnull(0, l, &mut c);
    let ints = l.classes.load("[I")?;
    let children = l.classes.load(sp::CHILDREN)?;
    macro_rules! axis {
        ($owner:expr,$i:expr,$a:expr,$b:expr) => {{
            get!("axis", "I");
            c.push(If(INT));
            object!($owner, $i, $b);
            c.push(Else);
            object!($owner, $i, $a);
            c.push(End);
        }};
    }
    macro_rules! copied {
        () => {
            c.extend([
                I32Const(0),
                I32Const(3),
                W::ArrayCopy {
                    array_type_index_dst: ints,
                    array_type_index_src: ints,
                },
            ])
        };
    }
    match k {
        "<init>" if m.descriptor == SET_BASIC => c.extend([
            LocalGet(0),
            LocalGet(1),
            I32Const((n == sp::VERTICAL).into()),
            ctor!(LAYOUT, sp::AXIS_INIT, class),
        ]),
        "<init>" => {
            put!("ui", BASIC_TYPE, LocalGet(1));
            put!("axis", "I", LocalGet(2));
            for (key, d, ty) in [
                ("components", sp::CHILDREN, children),
                ("sizes", "[I", ints),
            ] {
                c.extend([
                    LocalGet(0),
                    cast(class),
                    I32Const(3),
                    l.new_array(ty),
                    set!(key, d),
                ]);
            }
        }
        "setSizes" => {
            get!("sizes", "[I");
            c.extend([cast(ints), I32Const(0), LocalGet(1), cast(ints)]);
            copied!();
        }
        "getSizes" => {
            locals.push(PAYLOAD);
            c.extend([
                I32Const(3),
                l.new_array(ints),
                LocalTee(1),
                cast(ints),
                I32Const(0),
            ]);
            get!("sizes", "[I");
            c.push(cast(ints));
            copied!();
            c.push(LocalGet(1));
        }
        "resetSizeAt" | "resetToPreferredSizes" => {
            if k == "resetSizeAt" {
                get!("sizes", "[I");
                c.extend([cast(ints), LocalGet(1), I32Const(0), ArraySet(ints)]);
            }
            let basic = l.classes.load(BASIC)?;
            get!("ui", BASIC_TYPE);
            c.extend([
                cast(basic),
                I32Const(1),
                store(basic, slot(l, class, m, BASIC, "reset", "Z")?),
            ]);
        }
        "getLayoutAlignmentX" | "getLayoutAlignmentY" => c.push(F32Const(0.0.into())),
        "invalidateLayout" => {} // No layout cache to invalidate.
        "maximumLayoutSize" => {
            let ty = l.allocate(class, DIM)?;
            locals.push(PAYLOAD);
            c.extend([
                l.new_object(ty),
                LocalTee(2),
                I32Const(i32::MAX),
                I32Const(i32::MAX),
                ctor!(DIM, "(II)V", ty),
                LocalGet(2),
            ]);
        }
        "getPreferredSizeOfComponent" | "getSizeOfComponent" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(1),
                call!(
                    AWT,
                    if k == "getSizeOfComponent" {
                        "getSize"
                    } else {
                        "getPreferredSize"
                    },
                    SIZE
                ),
                LocalSet(2),
            ]);
            axis!(DIM, 2, "width", "height");
        }
        "getAvailableSize" => {
            axis!(DIM, 1, "width", "height");
            c.extend([LocalGet(2), RefIsNull, If(INT), I32Const(0), Else]);
            axis!(INS, 2, "left", "top");
            axis!(INS, 2, "right", "bottom");
            c.extend([I32Add, End, I32Sub]);
        }
        "getInitialLocation" => {
            c.extend([LocalGet(1), RefIsNull, If(INT), I32Const(0), Else]);
            axis!(INS, 1, "left", "top");
            c.push(End);
        }
        "setComponentToSize" => {
            locals.extend([I; 2]);
            c.extend([LocalGet(4), RefIsNull, I32Eqz, If(EMPTY)]);
            axis!(INS, 4, "top", "left");
            c.push(LocalSet(6));
            axis!(INS, 4, "bottom", "right");
            c.extend([LocalGet(6), I32Add, LocalSet(7), End]);
            axis!(DIM, 5, "height", "width");
            c.extend([LocalGet(7), I32Sub, LocalSet(7), LocalGet(1)]);
            for (horizontal, vertical) in [(3, 6), (6, 3), (2, 7), (7, 2)] {
                c.extend([LocalGet(vertical), LocalGet(horizontal)]);
                get!("axis", "I");
                c.push(Select);
            }
            c.push(call!(AWT, "setBounds", "(IIII)V"));
        }
        "updateComponents" | "syncSizes" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            get!("ui", BASIC_TYPE);
            c.extend([
                call!(BASIC, "getSplitPane", GET_PANE),
                LocalTee(1),
                RefIsNull,
                If(EMPTY),
                Return,
                End,
            ]);
            for (i, key) in [
                (0, "getLeftComponent"),
                (1, "getRightComponent"),
                (2, "getDivider"),
            ] {
                if i == 2 {
                    get!("ui", BASIC_TYPE);
                    c.push(call!(BASIC, key, GET_DIVIDER));
                } else {
                    c.extend([LocalGet(1), call!(PANE, key, GET)]);
                }
                c.push(LocalSet(2));
                if k == "updateComponents" {
                    get!("components", sp::CHILDREN);
                    c.extend([
                        cast(children),
                        I32Const(i),
                        ArrayGet(children),
                        LocalGet(2),
                        RefEq,
                        I32Eqz,
                        If(EMPTY),
                    ]);
                }
                get!("components", sp::CHILDREN);
                c.extend([cast(children), I32Const(i), LocalGet(2), ArraySet(children)]);
                get!("sizes", "[I");
                c.extend([
                    cast(ints),
                    I32Const(i),
                    LocalGet(2),
                    RefIsNull,
                    If(INT),
                    I32Const(0),
                    Else,
                ]);
                if k == "syncSizes" || i == 2 {
                    c.extend([
                        LocalGet(0),
                        LocalGet(2),
                        call!(
                            LAYOUT,
                            if k == "syncSizes" {
                                "getSizeOfComponent"
                            } else {
                                "getPreferredSizeOfComponent"
                            },
                            "(Ljava/awt/Component;)I"
                        ),
                    ]);
                } else {
                    c.push(I32Const(-1));
                }
                c.extend([End, ArraySet(ints)]);
                if k == "updateComponents" {
                    c.push(End);
                }
            }
        }
        "addLayoutComponent" => c.extend([
            LocalGet(0),
            LocalGet(2),
            LocalGet(1),
            call!(LAYOUT, k, "(Ljava/lang/String;Ljava/awt/Component;)V"),
        ]),
        _ => bail!("unsupported split layout {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
