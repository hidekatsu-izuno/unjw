//! Keep the content border open along the selected tab.
use super::*;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    ops!(l, class, m, n, c);
    nonnull(0, l, &mut c);
    if k == "paintContentBorder" {
        locals.extend([
            ValType::I32,
            ValType::I32,
            ValType::I32,
            ValType::I32,
            PAYLOAD,
            ValType::I32,
        ]);
        pane!();
        c.extend([call!(CONT, "getInsets", "()Ljava/awt/Insets;"), LocalSet(8)]);
        for (a, b, get, pos, len, side, axis) in [
            ("left", "right", "getWidth", 4, 6, 2, "Width"),
            ("top", "bottom", "getHeight", 5, 7, 1, "Height"),
        ] {
            read!(INS, 8, a);
            c.push(LocalSet(pos));
            pane!();
            c.extend([call!(AWT, get, "()I"), LocalGet(pos), I32Sub]);
            read!(INS, 8, b);
            c.extend([
                I32Sub,
                LocalSet(len),
                LocalGet(2),
                I32Const(1),
                I32And,
                I32Const(side % 2),
                I32Eq,
                If(EMPTY),
                LocalGet(0),
                LocalGet(2),
            ]);
            get!("runCount", "I");
            get!(&format!("maxTab{axis}"), "I");
            c.extend([
                call!(BASIC, &format!("calculateTabArea{axis}"), "(III)I"),
                LocalSet(9),
                LocalGet(len),
                LocalGet(9),
                I32Sub,
                LocalSet(len),
                LocalGet(2),
                I32Const(side),
                I32Eq,
                If(EMPTY),
                LocalGet(pos),
                LocalGet(9),
                I32Add,
                LocalSet(pos),
                End,
                End,
            ]);
        }
        c.push(LocalGet(1));
        pane!();
        c.extend([
            call!(AWT, "getBackground", "()Ljava/awt/Color;"),
            call!(G, "setColor", COLOR),
            LocalGet(1),
            LocalGet(4),
            LocalGet(5),
            LocalGet(6),
            LocalGet(7),
            call!(G, "fillRect", BOX),
        ]);
        for edge in spec::EDGES {
            for idx in 0..=7 {
                c.push(LocalGet(idx));
            }
            c.push(call!(BASIC, edge, spec::EDGE));
        }
    } else {
        let horizontal = k.contains("Top") || k.contains("Bottom");
        let leading = k.contains("Top") || k.contains("Left");
        let side = match (horizontal, leading) {
            (true, true) => 1,
            (true, false) => 3,
            (false, true) => 2,
            (false, false) => 4,
        };
        let (pos, len, cross, extent, start, size) = if horizontal {
            (4, 6, 5, 7, "x", "width")
        } else {
            (5, 7, 4, 6, "y", "height")
        };
        locals.extend([
            PAYLOAD,
            ValType::I32,
            ValType::I32,
            ValType::I32,
            ValType::I32,
        ]);
        c.extend([
            LocalGet(pos),
            LocalGet(len),
            I32Add,
            I32Const(1),
            I32Sub,
            LocalSet(10),
            LocalGet(cross),
        ]);
        if !leading {
            c.extend([LocalGet(extent), I32Add, I32Const(1), I32Sub]);
        }
        c.extend([
            LocalSet(9),
            LocalGet(10),
            LocalSet(11),
            LocalGet(10),
            I32Const(1),
            I32Add,
            LocalSet(12),
            LocalGet(2),
            I32Const(side),
            I32Eq,
            LocalGet(3),
            I32Const(0),
            I32GeS,
            I32And,
            If(EMPTY),
            LocalGet(0),
        ]);
        pane!();
        c.extend([
            LocalGet(3),
            call!(BASIC, "getTabBounds", BOUNDS),
            LocalSet(8),
        ]);
        read!(RECT, 8, start);
        c.extend([I32Const(1), I32Sub, LocalSet(11)]);
        read!(RECT, 8, start);
        read!(RECT, 8, size);
        c.extend([I32Add, LocalSet(12), End, LocalGet(1)]);
        fetch!(
            if leading {
                "lightHighlight"
            } else {
                "darkShadow"
            },
            spec::COLOR
        );
        c.push(call!(G, "setColor", COLOR));
        for (from, to) in [(pos, 11), (12, 10)] {
            c.extend([LocalGet(from), LocalGet(to), I32LeS, If(EMPTY), LocalGet(1)]);
            for id in if horizontal {
                [from, 9, to, 9]
            } else {
                [9, from, 9, to]
            } {
                c.push(LocalGet(id));
            }
            c.extend([call!(G, "drawLine", BOX), End]);
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
