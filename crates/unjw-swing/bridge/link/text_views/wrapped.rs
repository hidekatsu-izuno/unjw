//! WrappedPlainView maps paragraph elements to independently reflowed lines.
use super::*;
use tv::wrapped::{DRAW_LINE, DRAW_TEXT, LINE, LOAD, METRICS_TYPE, SEG, WITH_WORDS, WRAPPED};
const READ_TEXT: &str = "(II)Ljava/lang/String;";
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut locals = vec![];
    ops!(l, class, m, n, c);
    macro_rules! host {
        () => {
            c.extend([LocalGet(0), call!(VIEW, "getContainer", v::HOST)])
        };
    }
    macro_rules! metrics {
        () => {
            get!("metrics", METRICS_TYPE)
        };
    }
    macro_rules! text {
        ($start:expr,$end:expr) => {
            c.extend([
                LocalGet(0),
                call!(VIEW, "getDocument", GET_DOC),
                LocalGet($start),
                LocalGet($end),
                LocalGet($start),
                I32Sub,
                call!(DOC, "getText", READ_TEXT),
            ])
        };
    }
    macro_rules! measure {
        () => {
            c.extend([
                RefFunc(vf!(METRICS, "charsWidth", "([CII)I")),
                RefFunc(vf!(tv::TAB, "nextTabStop", tv::EXPAND)),
                Call(l.import(Import::SwingGlyphSpan)),
            ])
        };
    }
    match k {
        "<init>" => {
            let (parent, sig) = if n == LINE {
                (VIEW, tv::INIT_VIEW)
            } else {
                (tv::BOX_VIEW, tv::AXIS_INIT)
            };
            let ty = l.classes.load(parent)?;
            let init = l
                .construct(class, &method(parent, k, sig), ty, class)?
                .context("wrapped view parent")?;
            c.extend([LocalGet(0), LocalGet(1)]);
            if n == WRAPPED {
                c.push(I32Const(1));
            }
            c.push(Call(init));
            if m.descriptor == WITH_WORDS {
                put!("wordWrap", "Z", LocalGet(2));
            }
        }
        _ if n == LINE => return line(l, class, m, c),
        "getTabSize" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                call!(VIEW, "getDocument", GET_DOC),
                lit!("tabSize"),
                call!(DOC, "getProperty", "(Ljava/lang/Object;)Ljava/lang/Object;"),
                LocalTee(1),
                RefIsNull,
                If(EMPTY),
                I32Const(8),
                Return,
                End,
                LocalGet(1),
                call!("java/lang/Integer", "intValue", "()I"),
            ]);
        }
        "getLineBuffer" => {
            locals.push(PAYLOAD);
            let ty = l.allocate(class, SEGMENT)?;
            let init = l
                .construct(class, &method(SEGMENT, "<init>", "()V"), ty, ty)?
                .context("wrapped segment")?;
            get!("lineBuffer", SEG);
            c.extend([
                RefIsNull,
                If(EMPTY),
                l.new_object(ty),
                LocalTee(1),
                Call(init),
            ]);
            put!("lineBuffer", SEG, LocalGet(1));
            c.push(End);
            get!("lineBuffer", SEG);
        }
        "updateMetrics" => {
            c.extend([LocalGet(0), cast(class)]);
            host!();
            host!();
            c.extend([
                call!(AWT, "getFont", tv::FONT),
                call!(
                    AWT,
                    "getFontMetrics",
                    "(Ljava/awt/Font;)Ljava/awt/FontMetrics;"
                ),
                store(class, slot(l, class, m, n, "metrics", METRICS_TYPE)?),
                LocalGet(0),
                cast(class),
                LocalGet(0),
                call!(n, "getTabSize", "()I"),
            ]);
            metrics!();
            c.extend([
                I32Const(109),
                call!(METRICS, "charWidth", "(C)I"),
                I32Mul,
                F32ConvertI32S,
                store(class, slot(l, class, m, n, "tabSize", "F")?),
            ]);
        }
        "nextTabStop" => {
            locals.extend([F, F]);
            get!("tabSize", "F");
            c.extend([
                LocalTee(3),
                F32Const(0f32.into()),
                F32Eq,
                If(EMPTY),
                LocalGet(1),
                Return,
                End,
            ]);
            get!("tabBase", "I");
            c.extend([
                F32ConvertI32S,
                LocalTee(4),
                LocalGet(1),
                LocalGet(4),
                F32Sub,
                LocalGet(3),
                F32Div,
                F32Trunc,
                F32Const(1f32.into()),
                F32Add,
                LocalGet(3),
                F32Mul,
                F32Add,
            ]);
        }
        "calculateBreakPosition" => {
            locals.push(I);
            text!(1, 2);
            c.push(call!(STRING, "toCharArray", "()[C"));
            c.push(cast(l.classes.load("[C")?));
            metrics!();
            c.extend([LocalGet(0), LocalGet(1), I32Const(1)]);
            get!("wordWrap", "Z");
            c.extend([I32Const(2), I32Mul, I32Add]);
            get!("tabBase", "I");
            c.extend([
                F32ConvertI32S,
                LocalGet(0),
                call!(tv::BOX_VIEW, "getWidth", "()I"),
                F32ConvertI32S,
            ]);
            measure!();
            c.extend([LocalSet(3), Drop, LocalGet(3)]);
        }
        "loadChildren" => {
            locals.extend([PAYLOAD, I, I, PAYLOAD, PAYLOAD]);
            let views = l.classes.load(v::VIEWS)?;
            let ty = l.allocate(class, LINE)?;
            let init = l
                .construct(class, &method(LINE, "<init>", tv::INIT_VIEW), ty, ty)?
                .context("new wrapped line")?;
            c.extend([
                LocalGet(0),
                call!(VIEW, "getElement", v::GET_ELEMENT),
                LocalTee(2),
                call!(ELEMENT, "getElementCount", "()I"),
                LocalTee(3),
                l.new_array(views),
                LocalSet(5),
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(4),
                LocalGet(3),
                I32GeS,
                BrIf(1),
                l.new_object(ty),
                LocalTee(6),
                LocalGet(2),
                LocalGet(4),
                call!(ELEMENT, "getElement", "(I)Ljavax/swing/text/Element;"),
                Call(init),
                LocalGet(5),
                cast(views),
                LocalGet(4),
                LocalGet(6),
                ArraySet(views),
                LocalGet(4),
                I32Const(1),
                I32Add,
                LocalSet(4),
                Br(0),
                End,
                End,
                LocalGet(0),
                I32Const(0),
                LocalGet(0),
                call!(VIEW, "getViewCount", "()I"),
                LocalGet(5),
                call!(VIEW, "replace", v::REPLACE),
            ]);
        }
        "setSize" | "getPreferredSpan" | "getMinimumSpan" | "getMaximumSpan" => {
            c.extend([
                LocalGet(0),
                call!(n, "updateMetrics", "()V"),
                LocalGet(0),
                LocalGet(1),
            ]);
            if k == "setSize" {
                c.push(LocalGet(2));
            }
            c.push(direct!(tv::BOX_VIEW, k, &m.descriptor));
        }
        "insertUpdate" | "removeUpdate" | "changedUpdate" => {
            c.extend([
                LocalGet(0),
                LocalGet(3),
                call!(n, "loadChildren", LOAD),
                LocalGet(0),
                RefNull(NULL_REF),
                I32Const(1),
                I32Const(1),
                call!(VIEW, "preferenceChanged", v::CHANGED),
            ]);
        }
        "paint" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(2),
                call!(SHAPE, "getBounds", BOUNDS),
                LocalSet(3),
                LocalGet(0),
                cast(class),
            ]);
            rect!(3, "x");
            c.extend([
                store(class, slot(l, class, m, n, "tabBase", "I")?),
                LocalGet(1),
            ]);
            host!();
            c.extend([
                call!(AWT, "getFont", tv::FONT),
                call!(G, "setFont", "(Ljava/awt/Font;)V"),
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                direct!(tv::BOX_VIEW, k, tv::PAINT),
            ]);
        }
        "paintRange" | "drawLine" | "drawSelectedText" | "drawUnselectedText" => {
            return paint::bind(l, class, m, c);
        }
        _ => bail!("wrapped plain view method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}

// All four operations traverse the same visual breaks. An oversized glyph
// always consumes one UTF-16 unit to keep scanning a narrow allocation.
fn line<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let k = m.name.as_str();
    let _n = LINE;
    ops!(l, class, m, _n, c);
    let mut locals = vec![
        I;
        match k {
            "getPreferredSpan" => 4,
            "paint" => 3,
            "modelToView" => 2,
            "viewToModel" => 1,
            _ => bail!("wrapped line {m:?}"),
        }
    ];
    // 6 parent, 7 metrics, 8 alloc, 9 start, 10 end, 11 break, 12 y, 13 height, 14 x, 15 test position.
    locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, I, I, I, I, I, I, I]);
    let wrap = l.classes.load(WRAPPED)?;
    c.extend([
        LocalGet(0),
        call!(VIEW, "getParent", v::PARENT),
        LocalSet(6),
    ]);
    if k == "getPreferredSpan" {
        invalid_axis!();
        c.extend([
            LocalGet(1),
            I32Eqz,
            If(EMPTY),
            LocalGet(6),
            call!(tv::BOX_VIEW, "getWidth", "()I"),
            F32ConvertI32S,
            Return,
            End,
        ]);
    } else {
        c.extend([
            LocalGet(if k == "viewToModel" { 3 } else { 2 }),
            call!(SHAPE, "getBounds", BOUNDS),
            LocalSet(8),
        ]);
        rect!(8, "y");
        c.push(LocalSet(12));
        rect!(8, "x");
        c.push(LocalSet(14));
    }
    field(
        wrap,
        read_slot(l, class, m, WRAPPED, "metrics", METRICS_TYPE)?,
        6,
        &mut c,
    );
    c.extend([
        LocalTee(7),
        call!(METRICS, "getHeight", "()I"),
        LocalSet(13),
        LocalGet(0),
        call!(VIEW, "getStartOffset", "()I"),
        LocalSet(9),
        LocalGet(0),
        call!(VIEW, "getEndOffset", "()I"),
        LocalSet(10),
    ]);
    if k == "modelToView" {
        c.extend([LocalGet(1), LocalGet(3)]);
        bias!("Forward");
        c.extend([RefEq, I32Eqz, I32Sub, LocalSet(15)]);
    } else if k == "viewToModel" {
        let a = l.classes.load(v::BIASES)?;
        c.extend([LocalGet(4), cast(a), I32Const(0)]);
        bias!("Forward");
        c.push(ArraySet(a));
    }
    c.extend([
        Block(EMPTY),
        Loop(EMPTY),
        LocalGet(6),
        LocalGet(9),
        LocalGet(10),
        call!(WRAPPED, "calculateBreakPosition", "(II)I"),
        LocalTee(11),
        LocalGet(9),
        I32LeS,
        If(EMPTY),
        LocalGet(9),
        I32Const(1),
        I32Add,
        LocalSet(11),
        End,
    ]);
    match k {
        "paint" => {
            use unjw_swing::api::{highlighter as hl, text::TEXT_COMPONENT};
            locals.extend([PAYLOAD, PAYLOAD]);
            let layered = l.classes.load(hl::LAYERED)?;
            c.extend([
                LocalGet(6),
                call!(VIEW, "getContainer", v::HOST),
                LocalTee(16),
                call!(TEXT_COMPONENT, "getHighlighter", hl::GET),
                LocalTee(17),
                RefTestNonNull(HeapType::Concrete(layered)),
                If(EMPTY),
                LocalGet(17),
                LocalGet(1),
                LocalGet(9),
                LocalGet(11),
                LocalGet(11),
                LocalGet(10),
                I32Eq,
                I32Sub,
                LocalGet(2),
                LocalGet(16),
                LocalGet(0),
                call!(hl::LAYERED, "paintLayeredHighlights", hl::LAYERS),
                End,
                LocalGet(6),
                LocalGet(9),
                LocalGet(11),
                LocalGet(1),
                LocalGet(14),
                LocalGet(12),
                LocalGet(7),
                call!(METRICS, "getAscent", "()I"),
                I32Add,
                call!(WRAPPED, "drawLine", DRAW_LINE),
            ]);
        }
        "modelToView" => c.extend([LocalGet(15), LocalGet(11), I32LtS, BrIf(1)]),
        "viewToModel" => c.extend([
            LocalGet(2),
            LocalGet(12),
            LocalGet(13),
            I32Add,
            F32ConvertI32S,
            F32Lt,
            BrIf(1),
        ]),
        _ => {}
    }
    if k == "getPreferredSpan" {
        c.extend([LocalGet(12), LocalGet(13), I32Add, LocalSet(12)]);
    }
    c.extend([LocalGet(11), LocalGet(10), I32GeS, BrIf(1)]);
    if k != "getPreferredSpan" {
        c.extend([LocalGet(12), LocalGet(13), I32Add, LocalSet(12)]);
    }
    c.extend([LocalGet(11), LocalSet(9), Br(0), End, End]);
    if k == "getPreferredSpan" {
        c.extend([LocalGet(12), F32ConvertI32S]);
    }
    if matches!(k, "modelToView" | "viewToModel") {
        let hit = k == "viewToModel";
        c.extend([
            LocalGet(0),
            call!(VIEW, "getDocument", GET_DOC),
            LocalGet(9),
            LocalGet(if hit { 11 } else { 1 }),
            LocalGet(9),
            I32Sub,
            call!(DOC, "getText", READ_TEXT),
            call!(STRING, "toCharArray", "()[C"),
            cast(l.classes.load("[C")?),
            LocalGet(7),
            LocalGet(6),
            LocalGet(9),
            I32Const(i32::from(hit)),
            LocalGet(14),
            F32ConvertI32S,
        ]);
        if hit {
            c.extend([LocalGet(1), LocalGet(14), F32ConvertI32S, F32Sub]);
        } else {
            c.push(F32Const(0f32.into()));
        }
        c.extend([
            RefFunc(vf!(METRICS, "charsWidth", "([CII)I")),
            RefFunc(vf!(tv::TAB, "nextTabStop", tv::EXPAND)),
            Call(l.import(Import::SwingGlyphSpan)),
        ]);
        if hit {
            c.extend([
                LocalSet(15),
                Drop,
                LocalGet(15),
                LocalGet(11),
                I32Const(1),
                I32Sub,
                LocalGet(15),
                LocalGet(11),
                I32LtS,
                Select,
            ]);
        } else {
            c.extend([Drop, I32TruncSatF32S, LocalGet(14), I32Add, LocalSet(14)]);
            let r = l.classes.load(RECT)?;
            for (key, val) in [
                ("x", LocalGet(14)),
                ("y", LocalGet(12)),
                ("width", I32Const(1)),
                ("height", LocalGet(13)),
            ] {
                c.extend([
                    LocalGet(8),
                    cast(r),
                    val,
                    store(r, slot(l, class, m, RECT, key, "I")?),
                ]);
            }
            c.push(LocalGet(8));
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}

mod paint;
