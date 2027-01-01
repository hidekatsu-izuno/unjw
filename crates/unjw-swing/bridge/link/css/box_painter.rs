//! CSS box margins and padding are floating point. Border insets are
//! integral device pixels, including when legacy CSS units are in use.
use super::*;
use unjw_swing::api::{
    css::box_painter::{BOX, COLOR, INIT, SIDES},
    highlighter::{VIEW, view},
    text::ELEMENT,
    text_views,
};
const G: &str = "java/awt/Graphics";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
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
    macro_rules! get {
        ($key:expr,$ty:expr) => {
            field(class, read_slot(l, class, m, BOX, $key, $ty)?, 0, &mut c)
        };
    }
    macro_rules! write {
        ($key:expr,$ty:expr) => {
            c.push(store(class, slot(l, class, m, BOX, $key, $ty)?))
        };
    }
    macro_rules! prop {
        ($set:expr,$key:expr,$fallback:expr,$scratch:expr) => {{
            let id = l.classes.load(spec::KEY)?;
            c.extend([
                LocalGet($set),
                Call(l.initialize(id)),
                GlobalGet(symbol(l, class, m, spec::KEY, $key)?),
                call!(attr::ATTR, "getAttribute", attr::GET),
                LocalTee($scratch),
                RefIsNull,
                If(BlockType::Result(PAYLOAD)),
                lit!($fallback),
                Else,
                LocalGet($scratch),
                call!(OBJ, "toString", spec::GET_TEXT),
                End,
            ]);
        }};
    }
    macro_rules! length {
        ($kind:expr) => {
            c.extend([
                call!(STR, "toCharArray", "()[C"),
                cast(l.classes.load("[C")?),
                I32Const($kind),
                I32Const(0),
                F32Const(0f32.into()),
                Call(l.import(Import::SwingCssNumber)),
                F32ReinterpretI32,
            ])
        };
    }
    // A painter keeps its original horizontal margins when the current view
    // has an explicit margin. Otherwise resolve the orientation-specific key.
    macro_rules! margin {
        ($side:expr,$set:expr,$view:expr,$scratch:expr,$num:expr) => {{
            let side = $side;
            if matches!(side, "left" | "right") {
                let id = l.classes.load(spec::KEY)?;
                c.extend([
                    LocalGet($set),
                    Call(l.initialize(id)),
                    GlobalGet(symbol(l, class, m, spec::KEY, &format!("margin-{side}"))?),
                    call!(attr::ATTR, "getAttribute", attr::GET),
                    RefIsNull,
                    If(BlockType::Result(ValType::F32)),
                ]);
                c.extend([
                    LocalGet($view),
                    call!(VIEW, "getElement", view::GET_ELEMENT),
                    call!(ELEMENT, "getName", spec::GET_TEXT),
                    LocalSet($scratch),
                    I32Const(0),
                ]);
                for tag in ["dir", "menu", "ol", "ul"] {
                    c.extend([
                        lit!(tag),
                        LocalGet($scratch),
                        call!(STR, "equals", attr::BOOL),
                        I32Or,
                    ]);
                }
                c.extend([
                    If(BlockType::Result(ValType::I32)),
                    LocalGet($view),
                    call!(VIEW, "getContainer", "()Ljava/awt/Container;"),
                    LocalTee($scratch),
                    RefIsNull,
                    If(BlockType::Result(ValType::I32)),
                    I32Const(1),
                    Else,
                    LocalGet($scratch),
                    call!(
                        "java/awt/Component",
                        "getComponentOrientation",
                        "()Ljava/awt/ComponentOrientation;"
                    ),
                    call!("java/awt/ComponentOrientation", "isLeftToRight", "()Z"),
                    End,
                    Else,
                    I32Const(1),
                    End,
                    If(BlockType::Result(PAYLOAD)),
                ]);
                prop!($set, &format!("margin-{side}-ltr"), "0", $scratch);
                c.push(Else);
                prop!($set, &format!("margin-{side}-rtl"), "0", $scratch);
                c.push(End);
                length!(guest::BOX_LENGTH);
                c.extend([
                    LocalTee($num),
                    F32Const((i32::MIN as f32).into()),
                    F32Eq,
                    If(BlockType::Result(ValType::F32)),
                ]);
                get!(&format!("{side}Margin"), "F");
                c.extend([Else, LocalGet($num), End, Else]);
                get!(&format!("{side}Margin"), "F");
                c.push(End);
            } else {
                get!(&format!("{side}Margin"), "F");
            }
        }};
    }
    match m.name.as_str() {
        "getBoxPainter" => {
            let id = l.allocate(class, BOX)?;
            let init = l
                .construct(class, &method(BOX, "<init>", INIT), id, id)?
                .context("stylesheet box painter")?;
            locals.push(PAYLOAD);
            c.extend([
                l.new_object(id),
                LocalTee(2),
                LocalGet(1),
                RefNull(NULL_REF),
                LocalGet(0),
                Call(init),
                LocalGet(2),
            ]);
        }
        "<init>" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet(3),
                LocalGet(1),
                call!(spec::SHEET, "getBackground", ctx::COLOR_GET),
            ]);
            write!("bg", COLOR);
            for side in SIDES {
                c.extend([LocalGet(0), cast(class)]);
                prop!(1, &format!("margin-{side}"), "0", 4);
                length!(guest::BOX_LENGTH);
                write!(&format!("{side}Margin"), "F");
                prop!(1, &format!("border-{side}-style"), "none", 4);
                c.extend([
                    lit!("none"),
                    call!(STR, "equals", attr::BOOL),
                    I32Eqz,
                    If(E),
                    LocalGet(0),
                    cast(class),
                ]);
                prop!(1, &format!("border-{side}-width"), "medium", 4);
                length!(guest::BORDER_LENGTH);
                c.push(I32TruncSatF32S);
                write!(&format!("{side}Width"), "I");
                c.extend([LocalGet(0), cast(class), LocalGet(3)]);
                prop!(1, &format!("border-{side}-color"), "currentColor", 4);
                c.extend([
                    call!(spec::SHEET, "stringToColor", spec::GET_COLOR),
                    LocalTee(4),
                    RefIsNull,
                    If(BlockType::Result(PAYLOAD)),
                    LocalGet(3),
                    LocalGet(1),
                    call!(spec::SHEET, "getForeground", ctx::COLOR_GET),
                    Else,
                    LocalGet(4),
                    End,
                ]);
                write!(&format!("{side}Color"), COLOR);
                c.push(End);
            }
        }
        "getInset" => {
            locals.extend([PAYLOAD, PAYLOAD, ValType::F32]);
            c.extend([
                LocalGet(2),
                call!(VIEW, "getAttributes", text_views::ATTR),
                LocalSet(3),
            ]);
            for (i, side) in SIDES.into_iter().enumerate() {
                c.extend([LocalGet(1), I32Const(i as i32 + 1), I32Eq, If(E)]);
                margin!(side, 3, 2, 4, 5);
                get!(&format!("{side}Width"), "I");
                c.extend([F32ConvertI32S, F32Add]);
                prop!(3, &format!("padding-{side}"), "0", 4);
                length!(guest::BOX_LENGTH);
                c.extend([F32Add, Return, End]);
            }
            throw(Builtin::IllegalArgumentException, l, &mut c);
        }
        "paint" => {
            // Clip the background and border strips to the margin box. Use the
            // original floating-point edges until conversion for Graphics.fillRect.
            locals.extend([ValType::I32; 5]);
            locals.extend([PAYLOAD, PAYLOAD, ValType::F32]);
            c.extend([
                LocalGet(6),
                call!(VIEW, "getAttributes", text_views::ATTR),
                LocalSet(13),
            ]);
            for (pos, span, start, end) in [(2, 4, "left", "right"), (3, 5, "top", "bottom")] {
                c.push(LocalGet(pos));
                margin!(start, 13, 6, 12, 14);
                c.extend([F32Add, I32TruncSatF32S, LocalSet(pos + 5), LocalGet(span)]);
                margin!(start, 13, 6, 12, 14);
                margin!(end, 13, 6, 12, 14);
                c.extend([F32Add, F32Sub, I32TruncSatF32S, LocalSet(span + 5)]);
            }
            let color = call!(G, "setColor", "(Ljava/awt/Color;)V");
            let fill = call!(G, "fillRect", "(IIII)V");
            get!("bg", COLOR);
            c.extend([
                LocalTee(12),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(1),
                LocalGet(12),
                color.clone(),
                LocalGet(1),
                LocalGet(7),
                LocalGet(8),
                LocalGet(9),
                LocalGet(10),
                fill.clone(),
                End,
            ]);
            for side in SIDES {
                get!(&format!("{side}Width"), "I");
                c.extend([LocalTee(11), I32Const(0), I32GtS, If(E), LocalGet(1)]);
                get!(&format!("{side}Color"), COLOR);
                c.extend([color.clone(), LocalGet(1), LocalGet(7)]);
                if side == "right" {
                    c.extend([LocalGet(9), I32Add, LocalGet(11), I32Sub]);
                }
                c.push(LocalGet(8));
                if side == "bottom" {
                    c.extend([LocalGet(10), I32Add, LocalGet(11), I32Sub]);
                }
                let vertical = matches!(side, "left" | "right");
                c.extend([
                    LocalGet(if vertical { 11 } else { 9 }),
                    LocalGet(if vertical { 10 } else { 11 }),
                    fill.clone(),
                    End,
                ]);
            }
        }
        _ => bail!("unknown CSS box operation {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
