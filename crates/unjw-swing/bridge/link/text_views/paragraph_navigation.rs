//! Row navigation preserves the caret's horizontal coordinate across lines.
use super::*;
use tv::geometry as geo;
use unjw_swing::api::{
    caret, highlighter as hl, laf,
    text::{BASE_DOC, TEXT_COMPONENT},
};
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
    macro_rules! rtl {
        ($doc:expr,$pos:expr) => {{
            c.extend([
                LocalGet($doc),
                RefTestNonNull(HeapType::Concrete(l.classes.load(BASE_DOC)?)),
                If(BlockType::Result(I)),
                LocalGet($doc),
                call!(BASE_DOC, "getBidiRootElement", v::GET_ELEMENT),
                LocalTee($doc),
                LocalGet($doc),
                $pos,
                call!(ELEMENT, "getElementIndex", "(I)I"),
                call!(ELEMENT, "getElement", "(I)Ljavax/swing/text/Element;"),
                call!(ELEMENT, "getAttributes", tv::ATTR),
                stat!(
                    attrs::STYLE,
                    "getBidiLevel",
                    "(Ljavax/swing/text/AttributeSet;)I"
                ),
                I32Const(1),
                I32And,
                Else,
                I32Const(0),
                End,
            ]);
        }};
    }
    if k == "flipEastAndWestAtEnds" {
        locals.extend([PAYLOAD, I]);
        let attr = Builtin::Text(crate::wasm::bytecode::text::Class::TextAttribute);
        let ty = l.classes.load_builtin(attr);
        c.extend([Call(l.initialize(ty))]);
        let key = l.object_constant(attr, "RUN_DIRECTION").index;
        for (owner, get) in [(attrs::ATTR, "getAttribute"), (DOC, "getProperty")] {
            if owner == attrs::ATTR {
                c.extend([
                    LocalGet(0),
                    call!(VIEW, "getElement", v::GET_ELEMENT),
                    call!(ELEMENT, "getAttributes", tv::ATTR),
                ]);
            } else {
                c.extend([LocalGet(0), call!(VIEW, "getDocument", GET_DOC)]);
            }
            c.extend([
                GlobalGet(key),
                call!(owner, get, attrs::GET),
                LocalTee(3),
                RefTestNonNull(HeapType::Concrete(l.classes.load("java/lang/Boolean")?)),
                If(EMPTY),
                LocalGet(3),
                call!("java/lang/Boolean", "booleanValue", "()Z"),
                Return,
                End,
            ]);
        }
        c.extend([
            LocalGet(0),
            call!(VIEW, "getDocument", GET_DOC),
            LocalSet(3),
            LocalGet(0),
            call!(VIEW, "getStartOffset", "()I"),
            LocalSet(4),
        ]);
        rtl!(3, LocalGet(4));
    } else if k == "getNextNorthSouthVisualPositionFrom" {
        // 6 row 7 text 8 caret / magic point 9 x
        locals.extend([I, PAYLOAD, PAYLOAD, I]);
        c.extend([
            LocalGet(1),
            I32Const(-1),
            I32Eq,
            If(EMPTY),
            LocalGet(0),
            call!(VIEW, "getViewCount", "()I"),
            I32Const(1),
            I32Sub,
            I32Const(0),
            LocalGet(4),
            I32Const(1),
            I32Eq,
            Select,
            LocalSet(6),
            Else,
            LocalGet(0),
            LocalGet(1),
            LocalGet(2),
        ]);
        bias!("Backward");
        c.extend([RefEq,LocalGet(1),I32Const(0),I32GtS,I32And,I32Sub,call!(tv::COMPOSITE,"getViewIndexAtPosition","(I)I"),
         I32Const(-1),I32Const(1),LocalGet(4),I32Const(1),I32Eq,Select,I32Add,LocalTee(6),LocalGet(0),call!(VIEW,"getViewCount","()I"),I32GeU,
         If(EMPTY),I32Const(-1),Return,End,End,
         LocalGet(0),call!(VIEW,"getContainer",v::HOST),LocalTee(7),call!(TEXT_COMPONENT,"getCaret",caret::GET),LocalTee(8),RefIsNull,I32Eqz,If(EMPTY),LocalGet(8),
         Call(l.virtual_call(class,&method("javax/swing/text/Caret","getMagicCaretPosition","()Ljava/awt/Point;"),true)?.0),LocalSet(8),End,LocalGet(8),RefIsNull,If(EMPTY),
         Block(EMPTY),Block(BlockType::Result(PAYLOAD)),TryTable(EMPTY,std::borrow::Cow::Borrowed(&[wasm_encoder::Catch::One{tag:exceptions::TAG,label:0}])),
         LocalGet(7),call!(TEXT_COMPONENT,"getUI",hl::GET_TEXT_UI),LocalGet(7),LocalGet(1),LocalGet(2),call!(laf::TEXT_DELEGATE,"modelToView","(Ljavax/swing/text/JTextComponent;ILjavax/swing/text/Position$Bias;)Ljava/awt/Rectangle;"),
         LocalTee(8),RefIsNull,I32Eqz,If(EMPTY)]);
        rect!(8, "x");
        c.extend([
            LocalSet(9),
            End,
            Br(2),
            End,
            Unreachable,
            End,
            LocalTee(8),
            RefTestNonNull(HeapType::Concrete(l.classes.load(BAD)?)),
            I32Eqz,
            If(EMPTY),
            LocalGet(8),
            Throw(exceptions::TAG),
            End,
            End,
            Else,
        ]);
        let point = "java/awt/Point";
        field(
            l.classes.load(point)?,
            read_slot(l, class, m, point, "x", "I")?,
            8,
            &mut c,
        );
        c.extend([LocalSet(9), End]);
        c.extend((0..=6).map(LocalGet));
        c.extend([LocalGet(9), call!(n, "getClosestPositionTo", geo::CLOSEST)]);
    } else {
        // 8 text, 9 row, 10 run, 11 run index, 12 start, 13 end,
        // 14 current, 15 direction, 16 geometry/doc, 17 x at chosen offset, 18 chosen
        locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, I, I, I, I, I, PAYLOAD, I, I]);
        let biases = l.classes.load(v::BIASES)?;
        c.extend([
            LocalGet(0),
            call!(VIEW, "getContainer", v::HOST),
            LocalSet(8),
            LocalGet(0),
            LocalGet(6),
            call!(VIEW, "getView", v::CHILD),
            LocalSet(9),
            LocalGet(5),
            cast(biases),
            I32Const(0),
        ]);
        bias!("Forward");
        c.extend([
            ArraySet(biases),
            LocalGet(0),
            call!(VIEW, "getStartOffset", "()I"),
            LocalSet(18),
            Block(EMPTY),
            Loop(EMPTY),
            LocalGet(11),
            LocalGet(9),
            call!(VIEW, "getViewCount", "()I"),
            I32GeS,
            BrIf(1),
            LocalGet(9),
            LocalGet(11),
            call!(VIEW, "getView", v::CHILD),
            LocalTee(10),
            call!(VIEW, "getStartOffset", "()I"),
            LocalSet(12),
            LocalGet(10),
            call!(VIEW, "getEndOffset", "()I"),
            LocalSet(13),
            LocalGet(0),
            call!(VIEW, "getDocument", GET_DOC),
            LocalSet(16),
        ]);
        rtl!(16, LocalGet(12));
        c.extend([
            If(EMPTY),
            I32Const(-1),
            LocalSet(15),
            LocalGet(13),
            I32Const(1),
            I32Sub,
            LocalSet(14),
            Else,
            I32Const(1),
            LocalSet(15),
            LocalGet(12),
            LocalSet(14),
            End,
            Block(EMPTY),
            Loop(EMPTY),
            LocalGet(14),
            LocalGet(12),
            I32LtS,
            LocalGet(14),
            LocalGet(13),
            I32GeS,
            I32Or,
            BrIf(1),
            LocalGet(14),
            LocalSet(18),
            LocalGet(8),
            LocalGet(14),
            call!(TEXT_COMPONENT, "modelToView", "(I)Ljava/awt/Rectangle;"),
            LocalSet(16),
        ]);
        rect!(16, "x");
        c.extend([
            LocalTee(17),
            LocalGet(7),
            I32GeS,
            If(EMPTY),
            Block(EMPTY),
            Loop(EMPTY),
            LocalGet(14),
            LocalGet(15),
            I32Add,
            LocalTee(14),
            LocalGet(12),
            I32LtS,
            LocalGet(14),
            LocalGet(13),
            I32GeS,
            I32Or,
            BrIf(1),
            LocalGet(8),
            LocalGet(14),
            call!(TEXT_COMPONENT, "modelToView", "(I)Ljava/awt/Rectangle;"),
            LocalSet(16),
        ]);
        rect!(16, "x");
        c.extend([
            LocalGet(17),
            I32Ne,
            BrIf(1),
            LocalGet(14),
            LocalSet(18),
            Br(0),
            End,
            End,
            LocalGet(18),
            Return,
            End,
            LocalGet(14),
            LocalGet(15),
            I32Add,
            LocalSet(14),
            Br(0),
            End,
            End,
            LocalGet(11),
            I32Const(1),
            I32Add,
            LocalSet(11),
            Br(0),
            End,
            End,
            LocalGet(18),
        ]);
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
