//! ImageView uses a private InlineView for fallback text. Its offsets index
//! the alternate string, independently of the image's document offset.
use super::*;
use unjw_swing::api::{style_context::COLOR_GET, text::SEGMENT};
const IMAGE: &str = "()Ljava/awt/Image;";
const STYLED: &str = "javax/swing/text/StyledDocument";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut locals = vec![];
    let mut c = vec![];
    nonnull(0, l, &mut c);
    ops!(l, class, m, n, c);
    macro_rules! integer {
        ($name:expr,$fallback:expr) => {{
            c.extend([
                LocalGet(0),
                call!(VIEW, "getElement", v::GET_ELEMENT),
                call!(ELEMENT, "getAttributes", tv::ATTR),
            ]);
            key!(h::ATTRIBUTE, $name, h::ATTRIBUTE_TYPE);
            c.extend([
                I32Const($fallback),
                stat!(h::HTML, "getIntegerAttributeValue", h::INTEGER),
                I32Const(0),
                stat!("java/lang/Math", "max", "(II)I"),
            ]);
        }};
    }
    macro_rules! inset {
        ($name:expr) => {{
            integer!($name, 0);
            integer!("BORDER", 0);
            c.push(I32Add);
        }};
    }
    macro_rules! size {
        ($dim:expr,$attr:expr,$img:expr,$temp:expr) => {{
            integer!($attr, 0);
            c.extend([
                LocalTee($temp),
                I32Eqz,
                If(E),
                LocalGet($img),
                RefNull(NULL_REF),
                call!("java/awt/Image", $dim, "(Ljava/awt/image/ImageObserver;)I"),
                LocalTee($temp),
                I32Const(0),
                I32LeS,
                If(E),
                I32Const(38),
                LocalSet($temp),
                End,
                End,
                LocalGet($temp),
            ]);
        }};
    }
    macro_rules! foreground {
        ($view:expr) => {
            c.extend([
                LocalGet(0),
                call!(VIEW, "getDocument", GET_DOC),
                LocalGet($view),
                call!(VIEW, "getAttributes", tv::ATTR),
                Call(
                    l.virtual_call(class, &method(STYLED, "getForeground", COLOR_GET), true)?
                        .0,
                ),
            ])
        };
    }
    match (n, k) {
        (spec::ALT, "<init>") => {
            let parent = l.classes.load(INLINE)?;
            let ctor = l
                .construct(class, &method(INLINE, k, tv::INIT_VIEW), parent, class)?
                .context("InlineView")?;
            c.extend([
                LocalGet(0),
                LocalGet(1),
                Call(ctor),
                LocalGet(0),
                LocalGet(2),
                call!(n, "reset", "(Ljava/lang/String;)V"),
            ]);
        }
        (spec::ALT, "reset") => {
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet(1),
                call!(STR, "toCharArray", "()[C"),
                store(class, slot(l, class, m, n, "text", "[C")?),
            ]);
        }
        (spec::ALT, "getStartOffset") => c.push(I32Const(0)),
        (spec::ALT, "getEndOffset") => {
            get!("text", "[C");
            c.extend([cast(l.classes.load("[C")?), ArrayLen]);
        }
        (spec::ALT, "breakView") => c.push(LocalGet(0)),
        (spec::ALT, "getText") => {
            let ty = l.allocate(class, SEGMENT)?;
            let ctor = l
                .construct(class, &method(SEGMENT, "<init>", "([CII)V"), ty, ty)?
                .context("Segment")?;
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(1),
                I32Const(0),
                I32LtS,
                LocalGet(2),
                LocalGet(0),
                call!(n, "getEndOffset", "()I"),
                I32GtS,
                I32Or,
                If(E),
            ]);
            throw(Builtin::RuntimeException, l, &mut c);
            c.extend([End, l.new_object(ty), LocalTee(3)]);
            get!("text", "[C");
            c.extend([
                LocalGet(1),
                LocalGet(2),
                LocalGet(1),
                I32Sub,
                Call(ctor),
                LocalGet(3),
            ]);
        }
        (spec::ALT, "getForeground") => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                call!(VIEW, "getParent", v::PARENT),
                LocalTee(1),
                RefIsNull,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
            ]);
            foreground!(1);
        }
        (spec::ALT, "paint") => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                call!(tv::GLYPH, "getGlyphPainter", tv::GET_PAINTER),
                LocalTee(3),
                RefIsNull,
                If(E),
                Return,
                End,
                LocalGet(1),
                LocalGet(0),
                call!(n, "getForeground", tv::COLOR),
                call!(G, "setColor", "(Ljava/awt/Color;)V"),
                LocalGet(3),
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                I32Const(0),
                LocalGet(0),
                call!(n, "getEndOffset", "()I"),
                call!(tv::PAINTER, "paint", tv::DRAW),
            ]);
        }
        (_, "getAltView") => {
            locals.extend([PAYLOAD, PAYLOAD]);
            let ty = l.allocate(class, spec::ALT)?;
            let ctor = l
                .construct(class, &method(spec::ALT, "<init>", spec::ALT_INIT), ty, ty)?
                .context("ImageLabelView")?;
            get!("altView", v::VIEW_TYPE);
            c.extend([
                LocalTee(1),
                RefIsNull,
                If(E),
                LocalGet(0),
                call!(IMG, "getAltText", css::GET_TEXT),
                LocalTee(2),
                RefIsNull,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
                l.new_object(ty),
                LocalTee(1),
                LocalGet(0),
                call!(VIEW, "getElement", v::GET_ELEMENT),
                LocalGet(2),
                Call(ctor),
            ]);
            put!("altView", v::VIEW_TYPE, LocalGet(1));
            c.extend([
                End,
                LocalGet(1),
                call!(VIEW, "getParent", v::PARENT),
                RefIsNull,
                If(E),
                LocalGet(1),
                LocalGet(0),
                call!(VIEW, "getParent", v::PARENT),
                call!(VIEW, "setParent", v::SET_PARENT),
                End,
                LocalGet(1),
            ]);
        }
        (_, "setSize") => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                call!(n, "getImage", IMAGE),
                RefIsNull,
                If(E),
                LocalGet(0),
                direct!(n, "getAltView", v::PARENT),
                LocalTee(3),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(3),
            ]);
            for (idx, space, offset) in [(1, "HSPACE", 38), (2, "VSPACE", 0)] {
                c.push(LocalGet(idx));
                inset!(space);
                c.extend([
                    I32Const(2),
                    I32Mul,
                    I32Const(offset),
                    I32Add,
                    F32ConvertI32S,
                    F32Sub,
                    F32Const(0f32.into()),
                    F32Max,
                ]);
            }
            c.extend([call!(VIEW, "setSize", "(FF)V"), End, End]);
        }
        (_, "getPreferredSpan") => {
            axis!();
            locals.extend([PAYLOAD, I, F]);
            c.extend([
                LocalGet(0),
                call!(n, "getImage", IMAGE),
                LocalTee(2),
                RefIsNull,
                If(E),
                F32Const(38f32.into()),
                LocalSet(4),
                LocalGet(0),
                direct!(n, "getAltView", v::PARENT),
                LocalTee(2),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(4),
                LocalGet(2),
                LocalGet(1),
                call!(VIEW, k, v::AXIS),
                F32Add,
                LocalSet(4),
                End,
                Else,
                LocalGet(1),
                I32Eqz,
                If(BlockType::Result(I)),
            ]);
            size!("getWidth", "WIDTH", 2, 3);
            c.push(Else);
            size!("getHeight", "HEIGHT", 2, 3);
            c.extend([
                End,
                F32ConvertI32S,
                LocalSet(4),
                End,
                LocalGet(4),
                LocalGet(1),
                I32Eqz,
                If(BlockType::Result(I)),
            ]);
            inset!("HSPACE");
            c.push(Else);
            inset!("VSPACE");
            c.extend([End, I32Const(2), I32Mul, F32ConvertI32S, F32Add]);
        }
        (_, "paint") => {
            // 3 allocation, 4 image, 5 icon/alt, 6 scratch, 7-10 inside bounds.
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, I, I, I, I, I]);
            let rect = l.classes.load(RECT)?;
            c.extend([
                LocalGet(2),
                call!(SHAPE, "getBounds", GET_BOUNDS),
                LocalSet(3),
                LocalGet(0),
                call!(n, "getImage", IMAGE),
                LocalSet(4),
            ]);
            for (name, id, space) in [
                ("x", 7, "HSPACE"),
                ("y", 8, "VSPACE"),
                ("width", 9, "HSPACE"),
                ("height", 10, "VSPACE"),
            ] {
                field(rect, read_slot(l, class, m, RECT, name, "I")?, 3, &mut c);
                inset!(space);
                if id >= 9 {
                    c.extend([I32Const(2), I32Mul, I32Sub]);
                } else {
                    c.push(I32Add);
                }
                c.push(LocalSet(id));
            }
            c.extend([
                LocalGet(4),
                RefIsNull,
                If(E),
                LocalGet(0),
                call!(n, "getNoImageIcon", "()Ljavax/swing/Icon;"),
                LocalTee(5),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(5),
                LocalGet(0),
                call!(VIEW, "getContainer", v::HOST),
                LocalGet(1),
                LocalGet(7),
                LocalGet(8),
                call!(
                    "javax/swing/Icon",
                    "paintIcon",
                    "(Ljava/awt/Component;Ljava/awt/Graphics;II)V"
                ),
                End,
                LocalGet(0),
                direct!(n, "getAltView", v::PARENT),
                LocalTee(5),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(3),
                LocalGet(7),
                I32Const(38),
                I32Add,
                LocalGet(8),
                LocalGet(9),
                I32Const(38),
                I32Sub,
                LocalGet(10),
                call!(RECT, "setBounds", "(IIII)V"),
                LocalGet(5),
                LocalGet(1),
                LocalGet(3),
                call!(VIEW, "paint", tv::PAINT),
                End,
                Else,
                LocalGet(1),
                LocalGet(4),
                LocalGet(7),
                LocalGet(8),
            ]);
            size!("getWidth", "WIDTH", 4, 6);
            size!("getHeight", "HEIGHT", 4, 6);
            c.extend([
                RefNull(NULL_REF),
                call!(
                    G,
                    "drawImage",
                    "(Ljava/awt/Image;IIIILjava/awt/image/ImageObserver;)Z"
                ),
                Drop,
                End,
            ]);
        }
        _ => bail!("unsupported HTML image method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
