//! Font measurements, text clipping, and drawing through the public AWT API.
use super::*;
const FRC: &str = "java/awt/font/FontRenderContext";
const GET_FRC: &str = "()Ljava/awt/font/FontRenderContext;";
const METRICS: &str = "(Ljava/awt/Font;)Ljava/awt/FontMetrics;";
const MEASURE: &str = "(Ljava/lang/String;Ljava/awt/FontMetrics;Z)F";
const CHARS: &str = "([CIILjava/awt/FontMetrics;Z)F";
const GET_FONT: &str = "()Ljava/awt/Font;";
const HINTS: &str = "java/awt/RenderingHints";
const COLOR: &str = "java/awt/Color";
const CONCAT: &str = "(Ljava/lang/String;)Ljava/lang/String;";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    ops!(l, class, m, c);
    match k {
        "isComplexLayout" => c.extend([
            LocalGet(0),
            LocalGet(1),
            LocalGet(2),
            stat!(FONT, "textRequiresLayout", d),
        ]),
        "getLeftSideBearing" => {
            locals.extend([PAYLOAD, PAYLOAD, I]);
            if d.contains("String") {
                c.extend([
                    LocalGet(2),
                    RefIsNull,
                    If(E),
                    I32Const(0),
                    Return,
                    End,
                    LocalGet(2),
                    call!(STR, "isEmpty", "()Z"),
                    If(E),
                    I32Const(0),
                    Return,
                    End,
                    LocalGet(2),
                    I32Const(0),
                    call!(STR, "charAt", "(I)C"),
                ]);
            } else {
                c.push(LocalGet(2));
            }
            c.extend([I32Const(87),I32Ne,If(E),I32Const(0),Return,End,LocalGet(1),call!(FM,"getFont",GET_FONT),LocalGet(1),call!(FM,"getFontRenderContext",GET_FRC),LocalTee(3),lit(l,"W"),call!(FONT,"createGlyphVector","(Ljava/awt/font/FontRenderContext;Ljava/lang/String;)Ljava/awt/font/GlyphVector;"),I32Const(0),LocalGet(3),F32Const(0f32.into()),F32Const(0f32.into()),call!("java/awt/font/GlyphVector","getGlyphPixelBounds","(ILjava/awt/font/FontRenderContext;FF)Ljava/awt/Rectangle;"),LocalSet(4)]);
            read!(RECT, 4, "x");
            let id = l.classes.load(HINTS)?;
            c.extend([
                I32Extend8S,
                LocalTee(5),
                I32Const(0),
                I32LtS,
                If(E),
                Call(l.initialize(id)),
            ]);
            for hint in [
                "VALUE_TEXT_ANTIALIAS_LCD_HRGB",
                "VALUE_TEXT_ANTIALIAS_LCD_HBGR",
            ] {
                c.extend([
                    LocalGet(3),
                    call!(FRC, "getAntiAliasingHint", "()Ljava/lang/Object;"),
                    global(l, class, m, HINTS, hint, p::OBJ, false)?,
                    RefEq,
                ]);
            }
            c.extend([I32Or, LocalGet(5), I32Add, Return, End, LocalGet(5)]);
        }
        "getFontMetrics" if !d.contains("Graphics") => c.extend([
            LocalGet(1),
            global(l, class, m, U, "DEFAULT_FRC", p::FRC, false)?,
            stat!(
                U,
                "fontMetrics",
                "(Ljava/awt/Font;Ljava/awt/font/FontRenderContext;)Ljava/awt/FontMetrics;"
            ),
        ]),
        "getFontMetrics" => {
            if !d.contains("Font;") {
                locals.push(PAYLOAD);
                c.extend([LocalGet(1), call!(G, "getFont", GET_FONT), LocalSet(2)]);
            }
            let tk = "java/awt/Toolkit";
            c.extend([
                LocalGet(0),
                RefIsNull,
                If(BlockType::Result(PAYLOAD)),
                stat!(tk, "getDefaultToolkit", "()Ljava/awt/Toolkit;"),
                LocalGet(2),
                call!(tk, k, METRICS),
                Else,
                LocalGet(0),
                LocalGet(2),
                call!(JC, k, METRICS),
                End,
            ]);
        }
        "getFontRenderContext" => c.extend([
            LocalGet(0),
            RefIsNull,
            If(BlockType::Result(PAYLOAD)),
            global(l, class, m, U, "DEFAULT_FRC", p::FRC, false)?,
            Else,
            LocalGet(0),
            LocalGet(0),
            call!(A, "getFont", GET_FONT),
            call!(A, "getFontMetrics", METRICS),
            call!(FM, k, GET_FRC),
            End,
        ]),
        "fontMetrics" => {
            locals.extend([PAYLOAD; 2]);
            let img = "java/awt/image/BufferedImage";
            let id = l.allocate(class, img)?;
            let hints = l.classes.load(HINTS)?;
            c.extend([
                l.new_object(id),
                LocalTee(2),
                I32Const(1),
                I32Const(1),
                I32Const(2),
                ctor!(img, "(III)V", id),
                LocalGet(2),
                call!(img, "createGraphics", "()Ljava/awt/Graphics2D;"),
                LocalTee(3),
                LocalGet(1),
                call!(FRC, "getTransform", "()Ljava/awt/geom/AffineTransform;"),
                call!(G2, "setTransform", "(Ljava/awt/geom/AffineTransform;)V"),
                Call(l.initialize(hints)),
            ]);
            for (key, name) in [
                ("KEY_TEXT_ANTIALIASING", "getAntiAliasingHint"),
                ("KEY_FRACTIONALMETRICS", "getFractionalMetricsHint"),
            ] {
                c.extend([
                    LocalGet(3),
                    global(
                        l,
                        class,
                        m,
                        HINTS,
                        key,
                        "Ljava/awt/RenderingHints$Key;",
                        false,
                    )?,
                    LocalGet(1),
                    call!(FRC, name, "()Ljava/lang/Object;"),
                    call!(
                        G2,
                        "setRenderingHint",
                        "(Ljava/awt/RenderingHints$Key;Ljava/lang/Object;)V"
                    ),
                ]);
            }
            c.extend([
                LocalGet(3),
                LocalGet(0),
                call!(G, "getFontMetrics", METRICS),
                LocalGet(3),
                call!(G, "dispose", "()V"),
            ]);
        }
        "stringWidth" => {
            let fp = d.ends_with("F");
            c.extend([
                LocalGet(2),
                RefIsNull,
                If(E),
                if fp {
                    F32Const(0f32.into())
                } else {
                    I32Const(0)
                },
                Return,
                End,
                LocalGet(2),
                LocalGet(1),
                if fp { LocalGet(3) } else { I32Const(0) },
                stat!(U, "getFontStringWidth", MEASURE),
            ]);
            if !fp {
                c.push(I32TruncSatF32S);
            }
        }
        "getFontCharWidth" => c.extend([
            LocalGet(0),
            stat!(STR, "valueOf", "(C)Ljava/lang/String;"),
            LocalGet(1),
            LocalGet(2),
            stat!(U, "getFontStringWidth", MEASURE),
        ]),
        "getFontStringWidth" | "getFontCharsWidth" => {
            let chars = k == "getFontCharsWidth";
            let fm = if chars { 3 } else { 1 };
            if chars {
                c.extend([
                    LocalGet(2),
                    I32Eqz,
                    If(E),
                    F32Const(0f32.into()),
                    Return,
                    End,
                ]);
            }
            c.extend([
                LocalGet(fm + 1),
                If(BlockType::Result(ValType::F32)),
                LocalGet(fm),
                call!(FM, "getFont", GET_FONT),
                LocalGet(0),
            ]);
            if chars {
                c.extend([LocalGet(1), LocalGet(1), LocalGet(2), I32Add]);
            }
            let sig = if chars {
                "([CIILjava/awt/font/FontRenderContext;)Ljava/awt/geom/Rectangle2D;"
            } else {
                "(Ljava/lang/String;Ljava/awt/font/FontRenderContext;)Ljava/awt/geom/Rectangle2D;"
            };
            c.extend([
                LocalGet(fm),
                call!(FM, "getFontRenderContext", GET_FRC),
                call!(FONT, "getStringBounds", sig),
                call!("java/awt/geom/Rectangle2D", "getWidth", "()D"),
                F32DemoteF64,
                Else,
                LocalGet(fm),
                LocalGet(0),
            ]);
            if chars {
                c.extend([LocalGet(1), LocalGet(2), call!(FM, "charsWidth", "([CII)I")]);
            } else {
                c.push(call!(FM, "stringWidth", "(Ljava/lang/String;)I"));
            }
            c.extend([F32ConvertI32S, End]);
        }
        "clipStringIfNecessary" => c.extend([
            LocalGet(0),
            LocalGet(1),
            LocalGet(2),
            LocalGet(3),
            stat!(bg::GRAPHICS, "getClippedString", bg::CLIP),
        ]),
        "clipString" => {
            locals.extend([I; 2]);
            c.extend([
                LocalGet(3),
                LocalGet(1),
                lit(l, "..."),
                call!(FM, "stringWidth", "(Ljava/lang/String;)I"),
                I32Sub,
                LocalTee(3),
                I32Const(0),
                I32LeS,
                If(E),
                lit(l, "..."),
                Return,
                End,
                Block(E),
                Loop(E),
                LocalGet(4),
                LocalGet(2),
                call!(STR, "length", "()I"),
                I32GeU,
                BrIf(1),
                LocalGet(5),
                LocalGet(1),
                LocalGet(2),
                LocalGet(4),
                call!(STR, "charAt", "(I)C"),
                call!(FM, "charWidth", "(C)I"),
                I32Add,
                LocalTee(5),
                LocalGet(3),
                I32GtS,
                BrIf(1),
                LocalGet(4),
                I32Const(1),
                I32Add,
                LocalSet(4),
                Br(0),
                End,
                End,
                LocalGet(2),
                I32Const(0),
                LocalGet(4),
                call!(STR, "substring", "(II)Ljava/lang/String;"),
                lit(l, "..."),
                call!(STR, "concat", CONCAT),
            ]);
        }
        "useSelectedTextColor" => {
            let painter = "javax/swing/text/DefaultHighlighter$DefaultHighlightPainter";
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                call!(
                    "javax/swing/text/Highlighter$Highlight",
                    "getPainter",
                    "()Ljavax/swing/text/Highlighter$HighlightPainter;"
                ),
                LocalTee(2),
                test!(painter),
                I32Eqz,
                If(E),
                I32Const(0),
                Return,
                End,
                LocalGet(2),
                call!(painter, "getColor", "()Ljava/awt/Color;"),
                LocalTee(2),
                RefIsNull,
                If(BlockType::Result(I)),
                I32Const(1),
                Else,
                LocalGet(2),
                LocalGet(1),
                call!(TEXT, "getSelectionColor", "()Ljava/awt/Color;"),
                call!(COLOR, "equals", "(Ljava/lang/Object;)Z"),
                End,
            ]);
        }
        "displayPropertiesToCSS" => {
            locals.push(PAYLOAD);
            macro_rules! append {
                ($s:expr) => {
                    c.extend([
                        LocalGet(2),
                        lit(l, $s),
                        call!(STR, "concat", CONCAT),
                        LocalSet(2),
                    ])
                };
            }
            c.extend([
                lit(l, "body {"),
                LocalSet(2),
                LocalGet(0),
                RefIsNull,
                I32Eqz,
                If(E),
            ]);
            append!(" font-family: \"");
            c.extend([
                LocalGet(2),
                LocalGet(0),
                call!(FONT, "getFamily", "()Ljava/lang/String;"),
            ]);
            for (from, to) in [("\\", "\\\\"), ("\"", "\\\"")] {
                c.extend([
                    lit(l, from),
                    lit(l, to),
                    call!(
                        STR,
                        "replace",
                        "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Ljava/lang/String;"
                    ),
                ]);
            }
            c.extend([call!(STR, "concat", CONCAT), LocalSet(2)]);
            append!("\" ;  font-size: ");
            c.extend([
                LocalGet(2),
                LocalGet(0),
                call!(FONT, "getSize", "()I"),
                stat!(INT, "toString", "(I)Ljava/lang/String;"),
                call!(STR, "concat", CONCAT),
                LocalSet(2),
            ]);
            append!("pt ;");
            for (name, rule) in [
                ("isBold", " font-weight: 700 ; "),
                ("isItalic", " font-style: italic ; "),
            ] {
                c.extend([LocalGet(0), call!(FONT, name, "()Z"), If(E)]);
                append!(rule);
                c.push(End);
            }
            c.extend([End, LocalGet(1), RefIsNull, I32Eqz, If(E)]);
            append!(" color: #");
            for key in ["getRed", "getGreen", "getBlue"] {
                c.extend([
                    LocalGet(1),
                    call!(COLOR, key, "()I"),
                    I32Const(16),
                    I32LtS,
                    If(E),
                ]);
                append!("0");
                c.extend([
                    End,
                    LocalGet(2),
                    LocalGet(1),
                    call!(COLOR, key, "()I"),
                    stat!(INT, "toHexString", "(I)Ljava/lang/String;"),
                    call!(STR, "concat", CONCAT),
                    LocalSet(2),
                ]);
            }
            append!(" ; ");
            c.push(End);
            append!(" }");
            c.push(LocalGet(2));
        }
        _ => return drawing(l, class, m),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
fn drawing<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    ops!(l, class, m, c);
    let n = l.signature(d)?.params.len() as u32;
    let fp = d.contains("FF");
    let as_int = if fp { I32TruncSatF32S } else { Nop };
    let as_float = if fp { Nop } else { F32ConvertI32S };
    match k {
        "drawChars" => {
            c.extend([
                LocalGet(4),
                I32Const(0),
                I32LeS,
                If(E),
                LocalGet(5),
                Return,
                End,
                LocalGet(5),
                as_float.clone(),
                LocalGet(2),
                LocalGet(3),
                LocalGet(4),
                LocalGet(0),
                LocalGet(1),
                stat!(
                    U,
                    "getFontMetrics",
                    "(Ljavax/swing/JComponent;Ljava/awt/Graphics;)Ljava/awt/FontMetrics;"
                ),
                if n == 8 {
                    LocalGet(7)
                } else {
                    I32Const(i32::from(fp))
                },
                stat!(U, "getFontCharsWidth", CHARS),
                F32Add,
                // The advance is always measured in float coordinates. Only
                // the integer overload narrows the final x position.
                if fp { Nop } else { I32TruncSatF32S },
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                LocalGet(4),
                stat!(STR, "valueOf", "([CII)Ljava/lang/String;"),
                LocalGet(5),
                as_float.clone(),
                LocalGet(6),
                as_float,
                if n == 8 {
                    LocalGet(7)
                } else {
                    I32Const(i32::from(fp))
                },
                stat!(
                    U,
                    "drawString",
                    "(Ljavax/swing/JComponent;Ljava/awt/Graphics;Ljava/lang/String;FFZ)V"
                ),
            ]);
        }
        "drawString" if d.contains("Iterator") => {
            let layout = "java/awt/font/TextLayout";
            let id = l.allocate(class, layout)?;
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(1),
                test!(G2),
                If(BlockType::Result(ValType::F32)),
                l.new_object(id),
                LocalTee(n),
                LocalGet(2),
                LocalGet(1),
                call!(G2, "getFontRenderContext", GET_FRC),
                ctor!(
                    layout,
                    "(Ljava/text/AttributedCharacterIterator;Ljava/awt/font/FontRenderContext;)V",
                    id
                ),
                LocalGet(n),
                LocalGet(1),
                LocalGet(3),
                as_float.clone(),
                LocalGet(4),
                as_float.clone(),
                call!(layout, "draw", "(Ljava/awt/Graphics2D;FF)V"),
                LocalGet(n),
                call!(layout, "getAdvance", "()F"),
                Else,
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                as_int.clone(),
                LocalGet(4),
                as_int,
                call!(
                    G,
                    "drawString",
                    "(Ljava/text/AttributedCharacterIterator;II)V"
                ),
                LocalGet(3),
                as_float,
                End,
            ]);
        }
        "drawString" | "drawStringUnderlineCharAt" => {
            let underline = k.ends_with("At");
            let x = if underline { 4 } else { 3 };
            let y = x + 1;
            c.extend([
                LocalGet(2),
                RefIsNull,
                If(E),
                Return,
                End,
                LocalGet(2),
                call!(STR, "isEmpty", "()Z"),
                If(E),
                Return,
                End,
            ]);
            if fp {
                c.extend([
                    LocalGet(y + 1),
                    LocalGet(1),
                    test!(G2),
                    I32And,
                    If(E),
                    LocalGet(1),
                    LocalGet(2),
                    LocalGet(x),
                    LocalGet(y),
                    call!(G2, "drawString", "(Ljava/lang/String;FF)V"),
                    Else,
                ]);
            }
            c.extend([
                LocalGet(1),
                LocalGet(2),
                LocalGet(x),
                as_int.clone(),
                LocalGet(y),
                as_int.clone(),
                call!(G, "drawString", "(Ljava/lang/String;II)V"),
            ]);
            if fp {
                c.push(End);
            }
            if underline {
                locals.extend([PAYLOAD, I, I]);
                c.extend([
                    LocalGet(3),
                    LocalGet(2),
                    call!(STR, "length", "()I"),
                    I32GeU,
                    If(E),
                    Return,
                    End,
                    LocalGet(1),
                    call!(G, "getFontMetrics", "()Ljava/awt/FontMetrics;"),
                    LocalSet(n),
                    LocalGet(2),
                    LocalGet(3),
                    call!(STR, "charAt", "(I)C"),
                    LocalSet(n + 1),
                    LocalGet(y),
                    as_int.clone(),
                    LocalSet(n + 2),
                ]);
                if n == 8 {
                    c.extend([LocalGet(7),LocalGet(0),RefIsNull,I32Eqz,I32And,If(E),LocalGet(n+2),I32Const(0),LocalGet(n),call!(FM,"getFont",GET_FONT),LocalGet(n),call!(FM,"getFontRenderContext",GET_FRC),LocalGet(n+1),stat!(STR,"valueOf","(C)Ljava/lang/String;"),call!(FONT,"createGlyphVector","(Ljava/awt/font/FontRenderContext;Ljava/lang/String;)Ljava/awt/font/GlyphVector;"),call!("java/awt/font/GlyphVector","getVisualBounds","()Ljava/awt/geom/Rectangle2D;"),call!("java/awt/geom/RectangularShape","getMaxY","()D"),F64Ceil,I32TruncSatF64S,LocalGet(0),call!(JC,"getHeight","()I"),I32Const(2),I32Sub,LocalGet(n+2),I32Sub,stat!("java/lang/Math","min","(II)I"),stat!("java/lang/Math","max","(II)I"),I32Add,LocalSet(n+2),End]);
                }
                c.extend([
                    LocalGet(1),
                    LocalGet(x),
                    as_float,
                    LocalGet(n),
                    LocalGet(2),
                    I32Const(0),
                    LocalGet(3),
                    call!(STR, "substring", "(II)Ljava/lang/String;"),
                    call!(FM, "stringWidth", "(Ljava/lang/String;)I"),
                    F32ConvertI32S,
                    F32Add,
                    I32TruncSatF32S,
                    LocalGet(n + 2),
                    I32Const(1),
                    I32Add,
                    LocalGet(n),
                    LocalGet(n + 1),
                    call!(FM, "charWidth", "(C)I"),
                    I32Const(1),
                    call!(G, "fillRect", "(IIII)V"),
                ]);
            }
        }
        _ => bail!("unknown drawing helper {k}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
