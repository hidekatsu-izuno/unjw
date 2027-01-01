//! PlainView measures model ranges with the same UTF-16/tab walker as
//! GlyphPainter and WrappedPlainView. Only the line boundaries differ.
use super::*;
use tv::{plain as p, wrapped as w};
use unjw_swing::api::{
    highlighter as hl,
    text::{INPUT as FIELD, PASSWORD, TEXT_COMPONENT},
};
const READ_TEXT: &str = "(II)Ljava/lang/String;";
const FIELD_RANGE: &str = "javax/swing/BoundedRangeModel";
const GET_VIS: &str = "()Ljavax/swing/BoundedRangeModel;";
const G2: &str = "java/awt/Graphics2D";
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let mut locals = vec![];
    ops!(l, class, m, n, c);
    macro_rules! update {
        () => {
            c.extend([LocalGet(0), call!(n, "updateMetrics", "()V")])
        };
    }
    macro_rules! metrics {
        () => {
            get!("metrics", w::METRICS_TYPE)
        };
    }
    macro_rules! height {
        () => {{
            metrics!();
            c.push(call!(METRICS, "getHeight", "()I"));
        }};
    }
    macro_rules! element {
        () => {
            c.extend([LocalGet(0), call!(VIEW, "getElement", v::GET_ELEMENT)])
        };
    }
    macro_rules! measure {
        ($from:expr,$to:expr,$x:expr,$width:expr,$mode:expr) => {{
            c.extend([
                LocalGet(0),
                call!(VIEW, "getDocument", GET_DOC),
                LocalGet($from),
                LocalGet($to),
                LocalGet($from),
                I32Sub,
                call!(DOC, "getText", READ_TEXT),
                call!(STRING, "toCharArray", "()[C"),
                cast(l.classes.load("[C")?),
            ]);
            metrics!();
            c.extend([
                LocalGet(0),
                LocalGet($from),
                I32Const($mode),
                $x,
                $width,
                RefFunc(vf!(METRICS, "charsWidth", "([CII)I")),
                RefFunc(vf!(tv::TAB, "nextTabStop", tv::EXPAND)),
                Call(l.import(Import::SwingGlyphSpan)),
            ]);
        }};
    }
    macro_rules! base {
        ($id:expr) => {{
            c.extend([LocalGet(0), cast(class)]);
            rect!($id, "x");
            c.push(store(class, slot(l, class, m, n, "tabBase", "I")?));
        }};
    }
    match k {
        "<init>" => {
            let parent = p::parent(n);
            let ty = l.classes.load(parent)?;
            let ctor = l
                .construct(class, &method(parent, k, tv::INIT_VIEW), ty, class)?
                .context("plain view superclass")?;
            c.extend([LocalGet(0), LocalGet(1), Call(ctor)]);
        }
        _ if n == p::FIELD_VIEW => return field_view::bind(l, class, m, c),
        _ if n == p::PASSWORD_VIEW => return password::bind(l, class, m, c),
        "getTabSize" | "getLineBuffer" | "nextTabStop" | "updateMetrics" | "paintRange"
        | "drawSelectedText" | "drawUnselectedText" => return super::wrapped::bind(l, class, m, c),
        "setSize" => update!(),
        "getPreferredSpan" => {
            locals.extend([PAYLOAD, I, I, I, F, I]);
            invalid_axis!();
            update!();
            element!();
            c.extend([
                LocalTee(2),
                call!(ELEMENT, "getElementCount", "()I"),
                LocalSet(7),
                LocalGet(1),
                If(EMPTY),
                LocalGet(7),
            ]);
            height!();
            c.extend([
                I32Mul,
                F32ConvertI32S,
                Return,
                End,
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(3),
                LocalGet(7),
                I32GeS,
                BrIf(1),
            ]);
            for (get, id) in [("getStartOffset", 4), ("getEndOffset", 5)] {
                c.extend([
                    LocalGet(2),
                    LocalGet(3),
                    call!(ELEMENT, "getElement", "(I)Ljavax/swing/text/Element;"),
                    call!(ELEMENT, get, "()I"),
                    LocalSet(id),
                ]);
            }
            c.push(LocalGet(6));
            get!("tabBase", "I");
            c.extend([F32ConvertI32S, LocalSet(6)]);
            measure!(4, 5, LocalGet(6), F32Const(0f32.into()), 0);
            c.extend([
                Drop,
                F32Max,
                LocalSet(6),
                LocalGet(3),
                I32Const(1),
                I32Add,
                LocalSet(3),
                Br(0),
                End,
                End,
                LocalGet(6),
            ]);
        }
        "lineToRect" => {
            locals.push(PAYLOAD);
            update!();
            let r = l.classes.load(RECT)?;
            c.extend([
                LocalGet(1),
                call!(SHAPE, "getBounds", BOUNDS),
                LocalTee(3),
                cast(r),
            ]);
            rect!(3, "y");
            c.push(LocalGet(2));
            height!();
            c.extend([
                I32Mul,
                I32Add,
                store(r, slot(l, class, m, RECT, "y", "I")?),
                LocalGet(3),
                cast(r),
            ]);
            height!();
            c.extend([
                store(r, slot(l, class, m, RECT, "height", "I")?),
                LocalGet(3),
            ]);
        }
        "modelToView" => {
            locals.extend([I, PAYLOAD, I, F]);
            element!();
            c.extend([
                LocalGet(1),
                call!(ELEMENT, "getElementIndex", "(I)I"),
                LocalTee(4),
                I32Const(0),
                I32LtS,
                If(EMPTY),
                LocalGet(0),
                LocalGet(2),
                I32Const(0),
                call!(n, "lineToRect", p::RECTANGLE),
                Return,
                End,
                LocalGet(0),
                LocalGet(2),
                LocalGet(4),
                call!(n, "lineToRect", p::RECTANGLE),
                LocalSet(5),
            ]);
            base!(5);
            element!();
            c.extend([
                LocalGet(4),
                call!(ELEMENT, "getElement", "(I)Ljavax/swing/text/Element;"),
                call!(ELEMENT, "getStartOffset", "()I"),
                LocalSet(6),
            ]);
            let r = l.classes.load(RECT)?;
            c.extend([LocalGet(5), cast(r)]);
            rect!(5, "x");
            rect!(5, "x");
            c.extend([F32ConvertI32S, LocalSet(7)]);
            measure!(6, 1, LocalGet(7), F32Const(0f32.into()), 0);
            c.extend([
                Drop,
                I32TruncSatF32S,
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
            locals.extend([PAYLOAD, PAYLOAD, I, I, I, F, F]);
            let arr = l.classes.load(v::BIASES)?;
            c.extend([LocalGet(4), cast(arr), I32Const(0)]);
            bias!("Forward");
            c.push(ArraySet(arr));
            update!();
            c.extend([
                LocalGet(3),
                call!(SHAPE, "getBounds", BOUNDS),
                LocalSet(5),
                LocalGet(2),
            ]);
            rect!(5, "y");
            c.extend([
                F32ConvertI32S,
                F32Lt,
                If(EMPTY),
                LocalGet(0),
                call!(VIEW, "getStartOffset", "()I"),
                Return,
                End,
                LocalGet(2),
            ]);
            rect!(5, "y");
            c.extend([F32ConvertI32S, F32Sub]);
            height!();
            c.extend([
                F32ConvertI32S,
                F32Div,
                I32TruncSatF32S,
                LocalSet(7),
                LocalGet(2),
            ]);
            rect!(5, "y");
            rect!(5, "height");
            c.extend([I32Add, F32ConvertI32S, F32Gt, LocalGet(7)]);
            element!();
            c.extend([
                LocalTee(6),
                call!(ELEMENT, "getElementCount", "()I"),
                I32GeS,
                I32Or,
                If(EMPTY),
                LocalGet(0),
                call!(VIEW, "getEndOffset", "()I"),
                I32Const(1),
                I32Sub,
                Return,
                End,
                LocalGet(6),
                LocalGet(7),
                call!(ELEMENT, "getElement", "(I)Ljavax/swing/text/Element;"),
                LocalTee(6),
                call!(ELEMENT, "getStartOffset", "()I"),
                LocalSet(8),
                LocalGet(6),
                call!(ELEMENT, "getEndOffset", "()I"),
                I32Const(1),
                I32Sub,
                LocalSet(9),
            ]);
            base!(5);
            rect!(5, "x");
            c.extend([
                F32ConvertI32S,
                LocalSet(10),
                LocalGet(1),
                LocalGet(10),
                F32Sub,
                LocalTee(11),
                F32Const(0f32.into()),
                F32Lt,
                If(EMPTY),
                LocalGet(8),
                Return,
                End,
                LocalGet(11),
            ]);
            rect!(5, "width");
            c.extend([F32ConvertI32S, F32Gt, If(EMPTY), LocalGet(9), Return, End]);
            measure!(8, 9, LocalGet(10), LocalGet(11), 2);
            c.extend([LocalSet(7), Drop, LocalGet(7)]);
        }
        "drawLine" => {
            locals.push(PAYLOAD);
            element!();
            c.extend([
                LocalGet(1),
                call!(ELEMENT, "getElement", "(I)Ljavax/swing/text/Element;"),
                LocalSet(5),
                LocalGet(0),
                LocalGet(5),
                call!(ELEMENT, "getStartOffset", "()I"),
                LocalGet(5),
                call!(ELEMENT, "getEndOffset", "()I"),
                LocalGet(2),
                LocalGet(3),
                LocalGet(4),
                call!(
                    n,
                    "paintRange",
                    if d == p::LINE {
                        w::DRAW_LINE
                    } else {
                        w::DRAW_FP_LINE
                    }
                ),
            ]);
        }
        "paint" => {
            locals.extend([PAYLOAD, I, I, PAYLOAD, PAYLOAD, PAYLOAD]);
            update!();
            c.extend([LocalGet(2), call!(SHAPE, "getBounds", BOUNDS), LocalSet(3)]);
            base!(3);
            element!();
            c.extend([
                call!(ELEMENT, "getElementCount", "()I"),
                LocalSet(5),
                LocalGet(0),
                call!(VIEW, "getContainer", v::HOST),
                LocalSet(6),
                LocalGet(1),
                LocalGet(6),
                call!(AWT, "getFont", tv::FONT),
                call!(G, "setFont", "(Ljava/awt/Font;)V"),
                LocalGet(6),
                call!(TEXT_COMPONENT, "getHighlighter", hl::GET),
                LocalSet(7),
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(4),
                LocalGet(5),
                I32GeS,
                BrIf(1),
                LocalGet(7),
                RefTestNonNull(HeapType::Concrete(l.classes.load(hl::LAYERED)?)),
                If(EMPTY),
            ]);
            element!();
            c.extend([
                LocalGet(4),
                call!(ELEMENT, "getElement", "(I)Ljavax/swing/text/Element;"),
                LocalSet(8),
                LocalGet(7),
                LocalGet(1),
                LocalGet(8),
                call!(ELEMENT, "getStartOffset", "()I"),
                LocalGet(8),
                call!(ELEMENT, "getEndOffset", "()I"),
                I32Const(1),
                I32Sub,
                LocalGet(2),
                LocalGet(6),
                LocalGet(0),
                call!(hl::LAYERED, "paintLayeredHighlights", hl::LAYERS),
                End,
                LocalGet(0),
                LocalGet(4),
                LocalGet(1),
            ]);
            rect!(3, "x");
            rect!(3, "y");
            metrics!();
            c.extend([call!(METRICS, "getAscent", "()I"), I32Add, LocalGet(4)]);
            height!();
            c.extend([
                I32Mul,
                I32Add,
                call!(n, "drawLine", p::LINE),
                LocalGet(4),
                I32Const(1),
                I32Add,
                LocalSet(4),
                Br(0),
                End,
                End,
            ]);
        }
        "insertUpdate" | "removeUpdate" | "changedUpdate" => c.extend([
            LocalGet(0),
            LocalGet(1),
            LocalGet(2),
            LocalGet(3),
            call!(n, "updateDamage", v::UPDATE),
        ]),
        "updateDamage" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                RefNull(NULL_REF),
                I32Const(1),
                I32Const(1),
                call!(VIEW, "preferenceChanged", v::CHANGED),
                LocalGet(0),
                call!(VIEW, "getContainer", v::HOST),
                LocalTee(4),
                RefIsNull,
                If(EMPTY),
                Return,
                End,
                LocalGet(2),
                RefIsNull,
                If(EMPTY),
                LocalGet(4),
                call!(AWT, "repaint", "()V"),
                Return,
                End,
                LocalGet(0),
                I32Const(0),
            ]);
            element!();
            c.extend([
                call!(ELEMENT, "getElementCount", "()I"),
                I32Const(1),
                I32Sub,
                LocalGet(2),
                LocalGet(4),
                call!(n, "damageLineRange", p::DAMAGE),
            ]);
        }
        "damageLineRange" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                LocalGet(3),
                LocalGet(1),
                call!(n, "lineToRect", p::RECTANGLE),
                LocalSet(5),
                LocalGet(4),
            ]);
            for key in ["x", "y", "width", "height"] {
                rect!(5, key);
            }
            c.extend([
                LocalGet(2),
                LocalGet(1),
                I32Sub,
                I32Const(1),
                I32Add,
                I32Mul,
                call!(AWT, "repaint", "(IIII)V"),
            ]);
        }
        _ => bail!("unknown PlainView method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
mod field_view;
mod password;
