//! The masked path only needs the document length and the host echo
//! character. It never obtains an unmasked String for measuring or drawing.
use super::*;
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let n = p::PASSWORD_VIEW;
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let mut locals = vec![];
    ops!(l, class, m, n, c);
    let fp = d.contains("Graphics2D");
    if k == "drawEchoCharacter" {
        c.extend([
            LocalGet(1),
            LocalGet(4),
            stat!(STRING, "valueOf", "(C)Ljava/lang/String;"),
            LocalGet(2),
            LocalGet(3),
            if fp {
                call!(G2, "drawString", "(Ljava/lang/String;FF)V")
            } else {
                call!(G, "drawString", "(Ljava/lang/String;II)V")
            },
            LocalGet(2),
            LocalGet(1),
            call!(G, "getFontMetrics", tv::FM),
            LocalGet(4),
            call!(METRICS, "charWidth", "(C)I"),
        ]);
        if fp {
            c.extend([F32ConvertI32S, F32Add]);
        } else {
            c.push(I32Add);
        }
        c.push(End);
        return Ok(Body::new(locals, c));
    }
    let host = match k {
        "getPreferredSpan" => 2,
        "modelToView" => 4,
        "viewToModel" => 5,
        _ => 6,
    };
    locals.extend([PAYLOAD, PAYLOAD, I, I, I]);
    macro_rules! fallback {
        () => {{
            for i in 0..host {
                c.push(LocalGet(i));
            }
            c.extend([direct!(p::FIELD_VIEW, k, d), Return]);
        }};
    }
    macro_rules! length {
        () => {
            c.extend([
                LocalGet(0),
                call!(VIEW, "getDocument", GET_DOC),
                call!(DOC, "getLength", "()I"),
            ])
        };
    }
    macro_rules! width {
        () => {
            c.extend([
                LocalGet(host),
                LocalGet(host),
                call!(AWT, "getFont", tv::FONT),
                call!(
                    AWT,
                    "getFontMetrics",
                    "(Ljava/awt/Font;)Ljava/awt/FontMetrics;"
                ),
                LocalGet(host),
                call!(PASSWORD, "getEchoChar", "()C"),
                call!(METRICS, "charWidth", "(C)I"),
            ])
        };
    }
    if k == "viewToModel" {
        let arr = l.classes.load(v::BIASES)?;
        c.extend([LocalGet(4), cast(arr), I32Const(0)]);
        bias!("Forward");
        c.push(ArraySet(arr));
    }
    c.extend([
        LocalGet(0),
        call!(VIEW, "getContainer", v::HOST),
        LocalTee(host),
        RefTestNonNull(HeapType::Concrete(l.classes.load(PASSWORD)?)),
        I32Eqz,
        If(EMPTY),
    ]);
    match k {
        "getPreferredSpan" => fallback!(),
        "modelToView" => c.extend([RefNull(NULL_REF), Return]),
        "viewToModel" => c.extend([LocalGet(0), call!(VIEW, "getStartOffset", "()I"), Return]),
        _ => c.extend([LocalGet(2), Return]),
    }
    c.extend([
        End,
        LocalGet(host),
        call!(PASSWORD, "echoCharIsSet", "()Z"),
        I32Eqz,
        If(EMPTY),
    ]);
    fallback!();
    c.push(End);
    match k {
        "getPreferredSpan" => {
            c.extend([LocalGet(1), If(EMPTY)]);
            fallback!();
            c.push(End);
            width!();
            length!();
            c.extend([I32Mul, F32ConvertI32S]);
        }
        "modelToView" => {
            let r = l.classes.load(RECT)?;
            c.extend([
                LocalGet(0),
                LocalGet(2),
                call!(p::FIELD_VIEW, "adjustAllocation", p::ADJUST),
                call!(SHAPE, "getBounds", BOUNDS),
                LocalTee(5),
                cast(r),
            ]);
            rect!(5, "x");
            c.extend([
                LocalGet(1),
                LocalGet(0),
                call!(VIEW, "getStartOffset", "()I"),
                I32Sub,
            ]);
            width!();
            c.extend([
                I32Mul,
                I32Add,
                store(r, slot(l, class, m, RECT, "x", "I")?),
                LocalGet(5),
                cast(r),
                I32Const(1),
                store(r, slot(l, class, m, RECT, "width", "I")?),
                LocalGet(5),
            ]);
        }
        "viewToModel" => {
            width!();
            c.extend([
                LocalSet(7),
                LocalGet(0),
                LocalGet(3),
                call!(p::FIELD_VIEW, "adjustAllocation", p::ADJUST),
                call!(SHAPE, "getBounds", BOUNDS),
                LocalSet(6),
                LocalGet(7),
                I32Const(0),
                I32GtS,
                If(BlockType::Result(I)),
                LocalGet(1),
                I32TruncSatF32S,
            ]);
            rect!(6, "x");
            c.extend([
                I32Sub,
                LocalGet(7),
                I32DivS,
                Else,
                I32Const(i32::MAX),
                End,
                LocalTee(8),
                I32Const(0),
                I32LtS,
                If(EMPTY),
                I32Const(0),
                LocalSet(8),
                End,
                LocalGet(8),
            ]);
            length!();
            c.extend([I32GtS, If(EMPTY)]);
            length!();
            c.extend([
                LocalSet(8),
                End,
                LocalGet(0),
                call!(VIEW, "getStartOffset", "()I"),
                LocalGet(8),
                I32Add,
            ]);
        }
        "drawSelectedText" | "drawUnselectedText" => {
            c.push(LocalGet(1));
            if k == "drawSelectedText" {
                c.extend([
                    LocalGet(host),
                    call!(TEXT_COMPONENT, "getSelectedTextColor", tv::COLOR),
                ]);
            } else {
                c.extend([
                    LocalGet(host),
                    call!(AWT, "isEnabled", "()Z"),
                    If(BlockType::Result(PAYLOAD)),
                    LocalGet(host),
                    call!(AWT, "getForeground", tv::COLOR),
                    Else,
                    LocalGet(host),
                    call!(TEXT_COMPONENT, "getDisabledTextColor", tv::COLOR),
                    End,
                ]);
            }
            c.extend([
                call!(G, "setColor", "(Ljava/awt/Color;)V"),
                LocalGet(host),
                call!(PASSWORD, "getEchoChar", "()C"),
                LocalSet(8),
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(4),
                LocalGet(5),
                I32GeS,
                BrIf(1),
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                LocalGet(8),
                call!(
                    n,
                    "drawEchoCharacter",
                    if fp { p::ECHO_FP } else { p::ECHO }
                ),
                LocalSet(2),
                LocalGet(4),
                I32Const(1),
                I32Add,
                LocalSet(4),
                Br(0),
                End,
                End,
                LocalGet(2),
            ]);
        }
        _ => bail!("unknown PasswordView method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
