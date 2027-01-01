//! Text helpers and button label sizing for BasicGraphicsUtils.
use super::*;
use unjw_swing::api::{UTILITIES, label_layout::WITH_COMPONENT};
const FM: &str = "java/awt/FontMetrics";
const WIDTH: &str = "(Ljava/lang/String;)I";
const CHAR: &str = "java/lang/Character";
const RECT: &str = "java/awt/Rectangle";
const DIM: &str = "java/awt/Dimension";
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let k = m.name.as_str();
    let mut locals = vec![];
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    macro_rules! stat {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($t, $k, $d), false)?)
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! read {
        ($ty:expr,$i:expr,$key:expr) => {
            field(
                l.classes.load($ty)?,
                read_slot(l, class, m, $ty, $key, "I")?,
                $i,
                &mut c,
            )
        };
    }
    match k {
        "getPreferredButtonSize" => {
            nonnull(0, l, &mut c);
            locals.extend([PAYLOAD; 6]);
            c.extend([
                LocalGet(0),
                call!("java/awt/Container", "getComponentCount", "()I"),
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(0),
                call!(BUTTON, "getText", "()Ljava/lang/String;"),
                LocalSet(2),
            ]);
            let ty = l.allocate(class, RECT)?;
            let init = l
                .construct(class, &method(RECT, "<init>", "()V"), ty, ty)?
                .context("button label rectangle")?;
            for i in 3..=5 {
                c.extend([l.new_object(ty), LocalTee(i), Call(init)]);
            }
            c.extend([
                LocalGet(3),
                I32Const(0),
                I32Const(0),
                I32Const(32767),
                I32Const(32767),
                call!(RECT, "setBounds", "(IIII)V"),
                LocalGet(0),
                LocalGet(0),
                LocalGet(0),
                call!(AWT, "getFont", "()Ljava/awt/Font;"),
                call!(
                    AWT,
                    "getFontMetrics",
                    "(Ljava/awt/Font;)Ljava/awt/FontMetrics;"
                ),
                LocalGet(2),
                LocalGet(0),
                call!(BUTTON, "getIcon", "()Ljavax/swing/Icon;"),
            ]);
            for key in [
                "getVerticalAlignment",
                "getHorizontalAlignment",
                "getVerticalTextPosition",
                "getHorizontalTextPosition",
            ] {
                c.extend([LocalGet(0), call!(BUTTON, key, "()I")]);
            }
            c.extend([
                LocalGet(3),
                LocalGet(4),
                LocalGet(5),
                I32Const(0),
                LocalGet(1),
                LocalGet(2),
                RefIsNull,
                Select,
                stat!(UTILITIES, "layoutCompoundLabel", WITH_COMPONENT),
                Drop,
                LocalGet(0),
                call!("javax/swing/JComponent", "getInsets", "()Ljava/awt/Insets;"),
                LocalSet(6),
                LocalGet(4),
                LocalGet(5),
                call!(RECT, "union", "(Ljava/awt/Rectangle;)Ljava/awt/Rectangle;"),
                LocalSet(3),
            ]);
            let d = l.allocate(class, DIM)?;
            let init = l
                .construct(class, &method(DIM, "<init>", "(II)V"), d, d)?
                .context("button label size")?;
            c.extend([l.new_object(d), LocalTee(7)]);
            for (axis, a, z) in [("width", "left", "right"), ("height", "top", "bottom")] {
                read!(RECT, 3, axis);
                read!(INSETS, 6, a);
                read!(INSETS, 6, z);
                c.extend([I32Add, I32Add]);
            }
            c.extend([Call(init), LocalGet(7)]);
        }
        "getStringWidth" | "getClippedString" => {
            for empty in [false, true] {
                c.push(LocalGet(2));
                c.push(if empty {
                    call!(STR, "isEmpty", "()Z")
                } else {
                    RefIsNull
                });
                c.extend([
                    If(E),
                    if k == "getStringWidth" {
                        F32Const(0f32.into())
                    } else {
                        lit!("")
                    },
                    Return,
                    End,
                ]);
            }
            if k == "getStringWidth" {
                c.extend([LocalGet(1),call!(FM,"getFont","()Ljava/awt/Font;"),LocalGet(2),LocalGet(1),call!(FM,"getFontRenderContext","()Ljava/awt/font/FontRenderContext;"),call!("java/awt/Font","getStringBounds","(Ljava/lang/String;Ljava/awt/font/FontRenderContext;)Ljava/awt/geom/Rectangle2D;"),call!("java/awt/geom/Rectangle2D","getWidth","()D"),F32DemoteF64]);
            } else {
                locals.extend([I, I]);
                c.extend([
                    LocalGet(1),
                    LocalGet(2),
                    call!(FM, "stringWidth", WIDTH),
                    LocalGet(3),
                    I32LeS,
                    If(E),
                    LocalGet(2),
                    Return,
                    End,
                    LocalGet(3),
                    LocalGet(1),
                    lit!("..."),
                    call!(FM, "stringWidth", WIDTH),
                    I32Sub,
                    LocalSet(3),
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
                    lit!("..."),
                    call!(STR, "concat", "(Ljava/lang/String;)Ljava/lang/String;"),
                ]);
            }
        }
        "drawDashedRect" => {
            locals.push(I);
            for vertical in [false, true] {
                c.extend([
                    I32Const(0),
                    LocalSet(5),
                    Block(E),
                    Loop(E),
                    LocalGet(5),
                    LocalGet(if vertical { 4 } else { 3 }),
                    I32GeS,
                    BrIf(1),
                ]);
                for end in [false, true] {
                    c.push(LocalGet(0));
                    for i in [1, 2] {
                        c.push(LocalGet(i));
                        if vertical == (i == 2) {
                            c.extend([LocalGet(5), I32Add]);
                        } else if end {
                            c.extend([LocalGet(i + 2), I32Add, I32Const(1), I32Sub]);
                        }
                    }
                    c.extend([I32Const(1), I32Const(1), call!(G, "fillRect", "(IIII)V")]);
                }
                c.extend([
                    LocalGet(5),
                    I32Const(2),
                    I32Add,
                    LocalSet(5),
                    Br(0),
                    End,
                    End,
                ]);
            }
        }
        "drawString" if m.descriptor == b::STRING => {
            locals.extend([I, I]);
            c.extend([I32Const(-1), LocalSet(5), LocalGet(2), If(E)]);
            for (i, method_name) in [(5, "toUpperCase"), (6, "toLowerCase")] {
                c.extend([
                    LocalGet(1),
                    LocalGet(2),
                    I32Const(65535),
                    I32And,
                    stat!(CHAR, method_name, "(C)C"),
                    call!(STR, "indexOf", "(I)I"),
                    LocalSet(i),
                ]);
            }
            c.extend([
                LocalGet(6),
                LocalGet(5),
                I32LtU,
                If(E),
                LocalGet(6),
                LocalSet(5),
                End,
                End,
                LocalGet(0),
                LocalGet(1),
                LocalGet(5),
                LocalGet(3),
                LocalGet(4),
                stat!(b::GRAPHICS, "drawStringUnderlineCharAt", b::STRING),
            ]);
        }
        "drawString" => c.extend([
            LocalGet(1),
            LocalGet(2),
            LocalGet(3),
            LocalGet(4),
            call!(
                "java/awt/Graphics2D",
                "drawString",
                "(Ljava/lang/String;FF)V"
            ),
        ]),
        "drawStringUnderlineCharAt" => {
            let fp = m.descriptor != b::STRING;
            let g = u32::from(fp);
            let fm = 5 + g;
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(g + 1),
                RefIsNull,
                If(E),
                Return,
                End,
                LocalGet(g),
                call!(G, "getFontMetrics", "()Ljava/awt/FontMetrics;"),
                LocalSet(fm),
                LocalGet(g),
                LocalGet(g + 1),
                LocalGet(fm),
            ]);
            for coord in [3 + g, 4 + g] {
                c.push(LocalGet(coord));
                if fp {
                    c.push(I32TruncSatF32S);
                }
            }
            c.extend([
                LocalGet(2 + g),
                LocalGet(1 + g),
                call!(STR, "length", "()I"),
            ]);
            for (ty, key, d) in [
                (G, "drawString", "(Ljava/lang/String;II)V"),
                (STR, "substring", "(II)Ljava/lang/String;"),
                (STR, "charAt", "(I)C"),
                (FM, "stringWidth", WIDTH),
                (FM, "charWidth", "(C)I"),
                (G, "fillRect", "(IIII)V"),
            ] {
                c.push(RefFunc(
                    l.virtual_call(class, &method(ty, key, d), false)?.0,
                ));
            }
            c.push(Call(l.import(Import::SwingUnderline)));
        }
        _ => bail!("unknown BasicGraphicsUtils method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
