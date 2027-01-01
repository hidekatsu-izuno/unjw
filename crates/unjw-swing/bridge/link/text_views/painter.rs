use super::*;
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let _n = tv::PLAIN;
    let k = m.name.as_str();
    let mut locals = vec![];
    ops!(l, class, m, _n, c);
    macro_rules! metrics {
        () => {
            c.extend([
                stat!(TOOLKIT, "getDefaultToolkit", "()Ljava/awt/Toolkit;"),
                LocalGet(1),
                call!(tv::GLYPH, "getFont", tv::FONT),
                call!(
                    TOOLKIT,
                    "getFontMetrics",
                    "(Ljava/awt/Font;)Ljava/awt/FontMetrics;"
                ),
            ])
        };
    }
    macro_rules! span {
        ($mode:expr,$from:expr,$to:expr,$x:expr,$width:expr) => {{
            c.extend([
                LocalGet(1),
                $from,
                $to,
                call!(tv::GLYPH, "getText", "(II)Ljavax/swing/text/Segment;"),
                call!(SEGMENT, "toString", "()Ljava/lang/String;"),
                call!(STRING, "toCharArray", "()[C"),
                cast(l.classes.load("[C")?),
            ]);
            metrics!();
            if k == "getSpan" {
                c.push(LocalGet(4));
            } else {
                c.extend([LocalGet(1), call!(tv::GLYPH, "getTabExpander", tv::GET_TAB)]);
            }
            c.extend([
                $from,
                I32Const($mode),
                $x,
                $width,
                RefFunc(vf!(METRICS, "charsWidth", "([CII)I")),
                RefFunc(vf!(tv::TAB, "nextTabStop", tv::EXPAND)),
                Call(l.import(Import::SwingGlyphSpan)),
            ]);
        }};
    }
    match k {
        "<init>" => {}
        "getPainter" => c.push(LocalGet(0)),
        "getHeight" | "getAscent" | "getDescent" => {
            metrics!();
            c.extend([call!(METRICS, k, "()I"), F32ConvertI32S]);
        }
        "getSpan" => {
            span!(
                0,
                LocalGet(2),
                LocalGet(3),
                LocalGet(5),
                F32Const(0f32.into())
            );
            c.push(Drop);
        }
        "getBoundedPosition" => {
            locals.extend([I, I]);
            c.extend([LocalGet(1), call!(VIEW, "getEndOffset", "()I"), LocalSet(5)]);
            span!(1, LocalGet(2), LocalGet(5), LocalGet(3), LocalGet(4));
            c.extend([LocalSet(6), Drop, LocalGet(6)]);
        }
        "modelToView" => {
            locals.extend([PAYLOAD, I, F]);
            c.extend([
                LocalGet(4),
                call!(SHAPE, "getBounds", BOUNDS),
                LocalSet(5),
                LocalGet(1),
                call!(VIEW, "getStartOffset", "()I"),
                LocalSet(6),
            ]);
            rect!(5, "x");
            c.extend([F32ConvertI32S, LocalSet(7)]);
            span!(
                0,
                LocalGet(6),
                LocalGet(2),
                LocalGet(7),
                F32Const(0f32.into())
            );
            c.extend([Drop, LocalGet(7), F32Add, LocalSet(7)]);
            let r = l.classes.load(RECT)?;
            c.extend([
                LocalGet(5),
                cast(r),
                LocalGet(7),
                I32TruncSatF32S,
                store(r, slot(l, class, m, RECT, "x", "I")?),
                LocalGet(5),
                cast(r),
                I32Const(0),
                store(r, slot(l, class, m, RECT, "width", "I")?),
                LocalGet(5),
            ]);
        }
        "viewToModel" => {
            locals.extend([PAYLOAD, I, I, F, F]);
            c.extend([
                LocalGet(4),
                call!(SHAPE, "getBounds", BOUNDS),
                LocalSet(6),
                LocalGet(1),
                call!(VIEW, "getStartOffset", "()I"),
                LocalSet(7),
                LocalGet(1),
                call!(VIEW, "getEndOffset", "()I"),
                LocalSet(8),
            ]);
            rect!(6, "x");
            c.extend([
                F32ConvertI32S,
                LocalSet(9),
                LocalGet(2),
                LocalGet(9),
                F32Sub,
                LocalSet(10),
            ]);
            let a = l.classes.load(v::BIASES)?;
            c.extend([LocalGet(5), cast(a), I32Const(0)]);
            bias!("Forward");
            c.push(ArraySet(a));
            span!(2, LocalGet(7), LocalGet(8), LocalGet(9), LocalGet(10));
            c.extend([
                LocalSet(7),
                Drop,
                LocalGet(7),
                LocalGet(8),
                I32Const(1),
                I32Sub,
                stat!("java/lang/Math", "min", "(II)I"),
            ]);
        }
        "paint" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(3),
                call!(SHAPE, "getBounds", BOUNDS),
                LocalSet(6),
                LocalGet(2),
                LocalGet(1),
                call!(tv::GLYPH, "getFont", tv::FONT),
                call!(G, "setFont", "(Ljava/awt/Font;)V"),
                LocalGet(2),
                LocalGet(1),
                call!(tv::GLYPH, "getForeground", tv::COLOR),
                call!(G, "setColor", "(Ljava/awt/Color;)V"),
                LocalGet(2),
                LocalGet(1),
                LocalGet(4),
                LocalGet(5),
                call!(tv::GLYPH, "getText", "(II)Ljavax/swing/text/Segment;"),
                call!(SEGMENT, "toString", "()Ljava/lang/String;"),
            ]);
            rect!(6, "x");
            rect!(6, "y");
            metrics!();
            c.extend([
                call!(METRICS, "getAscent", "()I"),
                I32Add,
                call!(G, "drawString", "(Ljava/lang/String;II)V"),
            ]);
        }
        _ => bail!("unknown glyph painter method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
