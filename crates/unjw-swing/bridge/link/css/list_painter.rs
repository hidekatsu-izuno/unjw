//! List items may restart numbering and non-list children do not count.
use super::*;
use unjw_swing::api::icon;
use unjw_swing::api::{
    css::list_painter as list,
    highlighter::{VIEW, view},
    html,
    text::{ELEMENT, GET_LINE},
};
const GRAPHICS: &str = "java/awt/Graphics";
const FM: &str = "java/awt/FontMetrics";
const FONT: &str = "java/awt/Font";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    let n = m.class.as_str();
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($t:expr,$key:expr,$d:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($t, $key, $d),
                    matches!($t, attr::ATTR | ELEMENT),
                )?
                .0,
            )
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! constant {
        ($t:expr,$key:expr,$d:expr) => {{
            let id = l.classes.load($t)?;
            let slot = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: $t.into(),
                        name: $key.into(),
                        descriptor: $d.into(),
                    },
                    true,
                    false,
                )?
                .index;
            c.extend([Call(l.initialize(id)), GlobalGet(slot)]);
        }};
    }
    macro_rules! attrs {
        () => {
            call!(ELEMENT, "getAttributes", attr::PARENT)
        };
    }
    macro_rules! read {
        () => {
            call!(attr::ATTR, "getAttribute", attr::GET)
        };
    }
    macro_rules! get {
        ($key:expr,$ty:expr) => {
            field(class, read_slot(l, class, m, n, $key, $ty)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($key:expr,$ty:expr,$id:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet($id),
                store(class, slot(l, class, m, n, $key, $ty)?),
            ])
        };
    }
    macro_rules! chars {
        () => {
            c.extend([
                call!(STR, "toCharArray", "()[C"),
                cast(l.classes.load("[C")?),
            ])
        };
    }
    macro_rules! tag {
        ($key:expr) => {{
            constant!(attr::STYLE, "NameAttribute", attr::VALUE);
            c.push(read!());
            constant!(html::TAG, $key, html::TAG_TYPE);
            c.push(RefEq);
        }};
    }
    macro_rules! kind {
        ($id:expr) => {{
            constant!(spec::KEY, "LIST_STYLE_TYPE", spec::KEY_TYPE);
            c.extend([
                read!(),
                LocalTee($id),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet($id),
                call!(OBJ, "toString", spec::GET_TEXT),
                LocalSet($id),
                End,
            ]);
        }};
    }
    match m.name.as_str() {
        "getListPainter" => {
            locals.push(PAYLOAD);
            let ty = l.allocate(class, list::LIST)?;
            let init = l
                .construct(class, &method(list::LIST, "<init>", list::INIT), ty, ty)?
                .context("list painter")?;
            c.extend([
                l.new_object(ty),
                LocalTee(2),
                LocalGet(1),
                LocalGet(0),
                Call(init),
                LocalGet(2),
            ]);
        }
        "<init>" => {
            locals.push(PAYLOAD);
            put!("sheet", spec::view::SHEET_TYPE, 2);
            c.push(LocalGet(1));
            kind!(3);
            put!("type", spec::STRING, 3);
            locals.extend([PAYLOAD, PAYLOAD]);
            c.push(LocalGet(1));
            constant!(spec::KEY, "LIST_STYLE_IMAGE", spec::KEY_TYPE);
            c.extend([
                read!(),
                LocalTee(3),
                RefIsNull,
                If(E),
                Return,
                End,
                lit!("none"),
                LocalGet(3),
                call!(STR, "equals", attr::BOOL),
                If(E),
                Return,
                End,
                LocalGet(3),
                call!(OBJ, "toString", spec::GET_TEXT),
            ]);
            chars!();
            c.push(lit!(""));
            chars!();
            c.extend([
                I32Const(guest::format::IMAGE),
                I32Const(0),
                Call(l.import(Import::SwingCssFormat)),
                Call(l.call(
                    class,
                    &method(STR, "valueOf", "([C)Ljava/lang/String;"),
                    false,
                )?),
                LocalSet(3),
            ]);
            let url = l.allocate(class, "java/net/URL")?;
            let ctor = l
                .construct(
                    class,
                    &method(
                        "java/net/URL",
                        "<init>",
                        "(Ljava/net/URL;Ljava/lang/String;)V",
                    ),
                    url,
                    url,
                )?
                .context("marker URL")?;
            let image = l.allocate(class, icon::IMAGE_ICON)?;
            let init = l
                .construct(
                    class,
                    &method(icon::IMAGE_ICON, "<init>", "(Ljava/net/URL;)V"),
                    image,
                    image,
                )?
                .context("marker image")?;
            exceptions::open_catch(&mut c);
            c.extend([
                l.new_object(url),
                LocalTee(4),
                LocalGet(2),
                call!(spec::SHEET, "getBase", "()Ljava/net/URL;"),
                LocalGet(3),
                Call(ctor),
                Call(l.initialize(image)),
                l.new_object(image),
                LocalTee(5),
                LocalGet(4),
                Call(init),
            ]);
            put!("image", icon::ICON_TYPE, 5);
            c.push(Return);
            exceptions::close_catch(&mut c);
            let bad = l.classes.load("java/net/MalformedURLException")?;
            c.extend([
                LocalTee(3),
                RefTestNonNull(HeapType::Concrete(bad)),
                I32Eqz,
                If(E),
                LocalGet(3),
                Throw(exceptions::TAG),
                End,
            ]);
        }
        "getRenderIndex" => {
            locals.extend([
                PAYLOAD,
                PAYLOAD,
                ValType::I32,
                ValType::I32,
                PAYLOAD,
                ValType::I32,
            ]);
            c.extend([
                LocalGet(1),
                call!(VIEW, "getElement", view::GET_ELEMENT),
                LocalTee(3),
                attrs!(),
            ]);
            constant!(html::ATTRIBUTE, "START", html::ATTRIBUTE_TYPE);
            c.extend([
                read!(),
                LocalTee(7),
                RefIsNull,
                If(E),
                I32Const(1),
                LocalSet(8),
                Else,
                LocalGet(7),
                call!(OBJ, "toString", spec::GET_TEXT),
            ]);
            chars!();
            c.extend([
                I32Const(guest::HTML_NUMBER),
                I32Const(1),
                F32Const(0f32.into()),
                Call(l.import(Import::SwingCssNumber)),
                LocalSet(8),
                End,
                LocalGet(2),
                LocalTee(5),
                LocalSet(6),
                Block(E),
                Loop(E),
                LocalGet(6),
                I32Const(0),
                I32LtS,
                BrIf(1),
                LocalGet(3),
                LocalGet(6),
                call!(ELEMENT, "getElement", GET_LINE),
                attrs!(),
                LocalTee(4),
            ]);
            tag!("LI");
            c.extend([If(E), LocalGet(4)]);
            constant!(html::ATTRIBUTE, "VALUE", html::ATTRIBUTE_TYPE);
            c.extend([
                read!(),
                LocalTee(7),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(7),
                call!(OBJ, "toString", spec::GET_TEXT),
            ]);
            chars!();
            c.extend([
                I32Const(guest::HTML_NUMBER),
                I32Const(i32::MIN),
                F32Const(0f32.into()),
                Call(l.import(Import::SwingCssNumber)),
                LocalTee(2),
                I32Const(i32::MIN),
                I32Ne,
                If(E),
                LocalGet(5),
                LocalGet(6),
                I32Sub,
                LocalGet(2),
                I32Add,
                Return,
                End,
                End,
                Else,
                LocalGet(5),
                I32Const(1),
                I32Sub,
                LocalSet(5),
                End,
                LocalGet(6),
                I32Const(1),
                I32Sub,
                LocalSet(6),
                Br(0),
                End,
                End,
                LocalGet(5),
                LocalGet(8),
                I32Add,
            ]);
        }
        "paint" => {
            // 8 child, 9 host, 10 attributes, 11 type, 12 LTR, 13 width,
            // 14/15 location, 16 formatted counter, 17 metrics or font.
            locals.extend([
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                ValType::I32,
                ValType::I32,
                ValType::I32,
                ValType::I32,
                PAYLOAD,
                PAYLOAD,
            ]);
            c.extend([
                LocalGet(6),
                LocalGet(7),
                call!(VIEW, "getView", view::CHILD),
                LocalTee(8),
                call!(VIEW, "getElement", view::GET_ELEMENT),
                attrs!(),
            ]);
            tag!("LI");
            c.extend([
                I32Eqz,
                If(E),
                Return,
                End,
                LocalGet(6),
                call!(VIEW, "getContainer", "()Ljava/awt/Container;"),
                LocalTee(9),
                call!(
                    "java/awt/Component",
                    "getComponentOrientation",
                    "()Ljava/awt/ComponentOrientation;"
                ),
                call!("java/awt/ComponentOrientation", "isLeftToRight", "()Z"),
                LocalSet(12),
                LocalGet(8),
                call!(VIEW, "getAttributes", attr::PARENT),
                LocalTee(10),
            ]);
            kind!(11);
            c.extend([LocalGet(11), RefIsNull, If(E)]);
            get!("type", spec::STRING);
            c.extend([
                LocalTee(11),
                RefIsNull,
                If(E),
                LocalGet(6),
                call!(VIEW, "getElement", view::GET_ELEMENT),
                attrs!(),
            ]);
            tag!("OL");
            c.extend([
                If(BlockType::Result(PAYLOAD)),
                lit!("decimal"),
                Else,
                lit!("disc"),
                End,
                LocalSet(11),
                End,
                End,
                LocalGet(1),
                LocalGet(9),
                call!("java/awt/Component", "isEnabled", "()Z"),
                If(BlockType::Result(PAYLOAD)),
            ]);
            get!("sheet", spec::view::SHEET_TYPE);
            c.extend([
                LocalGet(10),
                call!(spec::SHEET, "getForeground", ctx::COLOR_GET),
                Else,
                lit!("textInactiveText"),
                Call(l.call(
                    class,
                    &method(
                        "javax/swing/UIManager",
                        "getColor",
                        "(Ljava/lang/Object;)Ljava/awt/Color;",
                    ),
                    false,
                )?),
                End,
                call!(GRAPHICS, "setColor", "(Ljava/awt/Color;)V"),
            ]);
            get!("image", icon::ICON_TYPE);
            c.extend([
                LocalTee(17),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(17),
                LocalGet(9),
                LocalGet(1),
                LocalGet(2),
                I32TruncSatF32S,
                LocalGet(12),
                If(BlockType::Result(ValType::I32)),
                I32Const(-5),
                LocalGet(17),
                call!(icon::IMAGE_ICON, "getIconWidth", "()I"),
                I32Sub,
                Else,
                LocalGet(4),
                I32TruncSatF32S,
                I32Const(5),
                I32Add,
                End,
                I32Add,
                LocalGet(3),
                I32TruncSatF32S,
                call!(
                    icon::IMAGE_ICON,
                    "paintIcon",
                    "(Ljava/awt/Component;Ljava/awt/Graphics;II)V"
                ),
                Return,
                End,
                LocalGet(1),
            ]);
            get!("sheet", spec::view::SHEET_TYPE);
            c.extend([
                LocalGet(10),
                call!(spec::SHEET, "getFont", ctx::SET_FONT),
                LocalTee(17),
                call!(GRAPHICS, "setFont", "(Ljava/awt/Font;)V"),
                LocalGet(17),
                call!(FONT, "getSize", "()I"),
                I32Const(3),
                I32DivS,
                LocalSet(13),
            ]);
            macro_rules! x {
                () => {
                    c.extend([
                        LocalGet(2),
                        I32TruncSatF32S,
                        LocalGet(12),
                        If(BlockType::Result(ValType::I32)),
                        I32Const(-5),
                        LocalGet(13),
                        I32Sub,
                        Else,
                        LocalGet(4),
                        I32TruncSatF32S,
                        I32Const(5),
                        I32Add,
                        End,
                        I32Add,
                        LocalSet(14),
                    ])
                };
            }
            x!();
            c.extend([
                LocalGet(3),
                I32TruncSatF32S,
                LocalGet(5),
                I32TruncSatF32S,
                I32Const(2),
                I32DivS,
                I32Add,
                LocalSet(15),
            ]);
            for (name, key) in [
                ("disc", "fillOval"),
                ("circle", "drawOval"),
                ("square", "drawRect"),
            ] {
                c.extend([
                    lit!(name),
                    LocalGet(11),
                    call!(STR, "equals", attr::BOOL),
                    If(E),
                    LocalGet(1),
                    LocalGet(14),
                    LocalGet(15),
                    LocalGet(13),
                    LocalGet(13),
                    call!(GRAPHICS, key, "(IIII)V"),
                    Return,
                    End,
                ]);
            }
            c.push(LocalGet(11));
            chars!();
            c.push(lit!(""));
            chars!();
            c.extend([
                LocalGet(12),
                If(BlockType::Result(ValType::I32)),
                I32Const(guest::format::MARKER_LTR),
                Else,
                I32Const(guest::format::MARKER_RTL),
                End,
                LocalGet(0),
                LocalGet(6),
                LocalGet(7),
                Call(
                    l.special_call(class, &method(n, "getRenderIndex", list::INDEX), false)?
                        .0,
                ),
                Call(l.import(Import::SwingCssFormat)),
                Call(l.call(
                    class,
                    &method(STR, "valueOf", "([C)Ljava/lang/String;"),
                    false,
                )?),
                LocalTee(16),
                call!(STR, "isEmpty", "()Z"),
                If(E),
                Return,
                End,
                LocalGet(1),
                call!(GRAPHICS, "getFontMetrics", "()Ljava/awt/FontMetrics;"),
                LocalTee(17),
                LocalGet(16),
                call!(FM, "stringWidth", "(Ljava/lang/String;)I"),
                LocalSet(13),
            ]);
            x!();
            c.extend([
                LocalGet(1),
                LocalGet(16),
                LocalGet(14),
                LocalGet(3),
                I32TruncSatF32S,
                LocalGet(17),
                call!(FM, "getAscent", "()I"),
                I32Add,
                call!(GRAPHICS, "drawString", "(Ljava/lang/String;II)V"),
            ]);
        }
        _ => bail!("unknown list decoration {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
