//! Guest font and icon callbacks. Rust measures and aligns both rectangles.
use super::*;
use unjw_swing::api::{
    UTILITIES,
    label_layout::{PREFIX, WITH_COMPONENT},
};
const EMPTY: BlockType = BlockType::Empty;
const STRING: &str = "java/lang/String";
const METRICS: &str = "java/awt/FontMetrics";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let dots = Call(
        l.string_literal(&"...".encode_utf16().collect::<Vec<_>>())
            .1,
    );
    macro_rules! invoke {
        ($ty:expr,$key:expr,$desc:expr) => {
            Call(l.virtual_call(class, &method($ty, $key, $desc), false)?.0)
        };
    }
    if m.name == "clippedText" {
        c.extend([
            LocalGet(0),
            I32Const(0),
            LocalGet(1),
            invoke!(STRING, "substring", "(II)Ljava/lang/String;"),
            dots,
            invoke!(STRING, "concat", "(Ljava/lang/String;)Ljava/lang/String;"),
            End,
        ]);
        return Ok(Body::new(vec![], c));
    }
    let offset = u32::from(m.descriptor == WITH_COMPONENT);
    let text = offset + 1;
    let icon = offset + 2;
    let view = offset + 7;
    let data = offset + 11;
    let ints = l.classes.load("[I")?;
    for arg in view..=view + 2 {
        nonnull(arg, l, &mut c);
    }
    c.extend([
        LocalGet(text),
        RefIsNull,
        If(EMPTY),
        Call(l.string_literal(&[]).1),
        LocalSet(text),
        End,
        I32Const(12),
        l.new_array(ints),
        LocalSet(data),
    ]);
    // Vertical/horizontal alignment, text placement, gap, orientation,
    // icon presence and the icon's width and height.
    for (i, arg) in [offset + 3, offset + 4, offset + 5, offset + 6, offset + 10]
        .into_iter()
        .enumerate()
    {
        c.extend([
            LocalGet(data),
            cast(ints),
            I32Const(i as i32),
            LocalGet(arg),
            ArraySet(ints),
        ]);
    }
    if offset == 1 {
        c.extend([
            LocalGet(data),
            cast(ints),
            I32Const(5),
            LocalGet(0),
            RefIsNull,
            If(BlockType::Result(ValType::I32)),
            I32Const(1),
            Else,
            LocalGet(0),
            invoke!(
                "java/awt/Component",
                "getComponentOrientation",
                "()Ljava/awt/ComponentOrientation;"
            ),
            invoke!("java/awt/ComponentOrientation", "isLeftToRight", "()Z"),
            I32Const(2),
            I32Mul,
            I32Const(1),
            I32Sub,
            End,
            ArraySet(ints),
        ]);
    }
    c.extend([
        LocalGet(icon),
        RefIsNull,
        I32Eqz,
        If(EMPTY),
        LocalGet(data),
        cast(ints),
        I32Const(6),
        I32Const(1),
        ArraySet(ints),
    ]);
    for (i, getter) in [(7, "getIconWidth"), (8, "getIconHeight")] {
        c.extend([
            LocalGet(data),
            cast(ints),
            I32Const(i),
            LocalGet(icon),
            Call(
                l.virtual_call(class, &method("javax/swing/Icon", getter, "()I"), true)?
                    .0,
            ),
            ArraySet(ints),
        ]);
    }
    c.push(End);
    let mut locals = vec![PAYLOAD];
    if offset == 1 {
        // HTML content wraps inside the view instead of being clipped with
        // an ellipsis. Measure its height after sizing the renderer child.
        use unjw_swing::api::highlighter::{VIEW, view::CHILD};
        let (html, natural, available) = (data + 1, data + 2, data + 3);
        locals.extend([PAYLOAD, ValType::I32, ValType::I32]);
        let rect = l.classes.load("java/awt/Rectangle")?;
        c.extend([
            LocalGet(0),
            RefIsNull,
            I32Eqz,
            LocalGet(text),
            invoke!(STRING, "isEmpty", "()Z"),
            I32Eqz,
            I32And,
            If(EMPTY),
            LocalGet(0),
            Call(
                l.string_literal(&"html".encode_utf16().collect::<Vec<_>>())
                    .1,
            ),
            invoke!(
                "javax/swing/JComponent",
                "getClientProperty",
                "(Ljava/lang/Object;)Ljava/lang/Object;"
            ),
            LocalTee(html),
            RefIsNull,
            I32Eqz,
            If(EMPTY),
            LocalGet(data),
            cast(ints),
            I32Const(9),
            I32Const(1),
            ArraySet(ints),
            LocalGet(data),
            cast(ints),
            I32Const(10),
            LocalGet(html),
            I32Const(0),
            invoke!(VIEW, "getPreferredSpan", "(I)F"),
            I32TruncSatF32S,
            LocalTee(natural),
            ArraySet(ints),
        ]);
        field(
            rect,
            read_slot(l, class, m, "java/awt/Rectangle", "width", "I")?,
            view,
            &mut c,
        );
        c.extend([
            LocalSet(available),
            LocalGet(icon),
            RefIsNull,
            I32Eqz,
            If(EMPTY),
            LocalGet(offset + 6),
            If(EMPTY),
            LocalGet(available),
            LocalGet(data),
            cast(ints),
            I32Const(7),
            ArrayGet(ints),
            LocalGet(offset + 10),
            I32Add,
            I32Sub,
            LocalSet(available),
            End,
            End,
            LocalGet(available),
            I32Const(0),
            I32GtS,
            LocalGet(available),
            LocalGet(natural),
            I32LtS,
            I32And,
            If(EMPTY),
            LocalGet(html),
            invoke!(VIEW, "getViewCount", "()I"),
            I32Const(1),
            I32Eq,
            If(EMPTY),
            LocalGet(html),
            I32Const(0),
            invoke!(VIEW, "getView", CHILD),
            LocalGet(available),
            F32ConvertI32S,
        ]);
        field(
            rect,
            read_slot(l, class, m, "java/awt/Rectangle", "height", "I")?,
            view,
            &mut c,
        );
        c.extend([
            F32ConvertI32S,
            I32Const(0),
            F32ConvertI32S,
            F32Max,
            invoke!(VIEW, "setSize", "(FF)V"),
            End,
            End,
            LocalGet(data),
            cast(ints),
            I32Const(11),
            LocalGet(html),
            I32Const(1),
            invoke!(VIEW, "getPreferredSpan", "(I)F"),
            I32TruncSatF32S,
            ArraySet(ints),
            End,
            End,
        ]);
    }
    c.extend([
        LocalGet(data),
        cast(ints),
        LocalGet(offset),
        LocalGet(text),
        dots,
        LocalGet(text),
        invoke!(STRING, "toCharArray", "()[C"),
        cast(l.classes.load("[C")?),
        LocalGet(view),
        LocalGet(view + 1),
        LocalGet(view + 2),
    ]);
    for name in ["x", "y", "width", "height"] {
        c.push(I32Const(
            slot(l, class, m, "java/awt/Rectangle", name, "I")? as i32,
        ));
    }
    for (name, desc) in [
        ("stringWidth", "(Ljava/lang/String;)I"),
        ("getHeight", "()I"),
        ("charWidth", "(C)I"),
    ] {
        c.push(RefFunc(
            l.virtual_call(class, &method(METRICS, name, desc), false)?
                .0,
        ));
    }
    c.extend([
        RefFunc(l.call(class, &method(UTILITIES, "clippedText", PREFIX), false)?),
        Call(l.import(Import::SwingLayoutLabel)),
        End,
    ]);
    Ok(Body::new(locals, c))
}
