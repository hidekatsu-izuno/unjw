use super::*;
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    parent: &str,
) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut locals = vec![];
    let mut c = vec![];
    nonnull(0, l, &mut c);
    ops!(l, class, m, n, c);
    let child = k == "paintChild";
    let rect = l.classes.load(RECT)?;
    macro_rules! coordinate {
        ($idx:expr,$name:expr) => {
            field(
                rect,
                read_slot(l, class, m, RECT, $name, "I")?,
                $idx,
                &mut c,
            )
        };
    }
    macro_rules! draw {
        ($idx:expr,$num:expr) => {{
            let list = n == LIST;
            if list {
                get!("listPainter", spec::LIST_PAINTER);
            } else {
                get!("painter", spec::BOX_PAINTER);
            }
            c.push(LocalGet(1));
            for key in ["x", "y", "width", "height"] {
                coordinate!($idx, key);
                c.push(F32ConvertI32S);
            }
            c.push(LocalGet(0));
            if list {
                c.extend([LocalGet($num), call!(lp::LIST, "paint", lp::PAINT)]);
            } else {
                c.push(call!(bp::BOX, "paint", bp::PAINT));
            }
        }};
    }
    macro_rules! base {
        () => {{
            c.extend([LocalGet(0), LocalGet(1), LocalGet(2)]);
            if child {
                c.push(LocalGet(3));
            }
            c.push(direct!(parent, k, &m.descriptor));
        }};
    }
    c.extend([LocalGet(2), RefIsNull, If(E), Return, End]);
    if n == LIST {
        get!("listPainter", spec::LIST_PAINTER);
    } else {
        get!("painter", spec::BOX_PAINTER);
    }
    c.extend([
        RefIsNull,
        If(E),
        LocalGet(0),
        call!(n, "setPropertiesFromAttributes", "()V"),
        End,
    ]);
    if child {
        if n == ROW {
            get!("multiRowCells", "Z");
            c.push(If(E));
        }
        draw!(2, 3);
        if n == ROW {
            c.push(End);
        }
        base!();
    } else if n == LIST {
        // A clip entirely in the margin misses the list child. Paint just
        // its marker when the child's vertical range still intersects.
        base!();
        locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, I, I]);
        c.extend([
            LocalGet(1),
            call!(G, "getClipBounds", GET_BOUNDS),
            LocalTee(3),
            RefIsNull,
            If(E),
            Return,
            End,
            LocalGet(2),
            call!(SHAPE, "getBounds", GET_BOUNDS),
            LocalSet(4),
        ]);
        coordinate!(3, "x");
        coordinate!(3, "width");
        c.push(I32Add);
        coordinate!(4, "x");
        c.extend([
            LocalGet(0),
            call!(tv::COMPOSITE, "getLeftInset", "()S"),
            I32Add,
            I32GeS,
            If(E),
            Return,
            End,
        ]);
        coordinate!(3, "y");
        coordinate!(3, "height");
        c.extend([
            I32Add,
            LocalSet(7),
            LocalGet(0),
            LocalGet(2),
            call!(tv::COMPOSITE, "getInsideAllocation", tv::geometry::INSIDE),
            LocalSet(5),
            Block(E),
            Loop(E),
            LocalGet(6),
            LocalGet(0),
            call!(VIEW, "getViewCount", "()I"),
            I32GeS,
            BrIf(1),
            LocalGet(4),
            LocalGet(5),
            call!(RECT, "setBounds", "(Ljava/awt/Rectangle;)V"),
            LocalGet(0),
            LocalGet(6),
            LocalGet(4),
            call!(tv::BOX_VIEW, "childAllocation", tv::geometry::CHILD),
        ]);
        coordinate!(4, "y");
        c.extend([LocalGet(7), I32GeS, BrIf(1)]);
        coordinate!(4, "y");
        coordinate!(4, "height");
        c.push(I32Add);
        coordinate!(3, "y");
        c.extend([I32GeS, If(E)]);
        draw!(4, 6);
        c.extend([
            End,
            LocalGet(6),
            I32Const(1),
            I32Add,
            LocalSet(6),
            Br(0),
            End,
            End,
        ]);
    } else {
        locals.push(PAYLOAD);
        c.extend([
            LocalGet(2),
            call!(SHAPE, "getBounds", GET_BOUNDS),
            LocalSet(3),
        ]);
        if n == ROW {
            get!("multiRowCells", "Z");
            c.extend([I32Eqz, If(E)]);
        }
        draw!(3, 0);
        if n == ROW {
            c.push(End);
        }
        base!();
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
