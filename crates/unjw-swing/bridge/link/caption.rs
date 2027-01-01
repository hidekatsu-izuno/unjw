//! Map accessible caption queries through the actual HTML view and its document.
use super::*;
use unjw_swing::api::{
    UTILITIES,
    accessible::{ACCESS_BUTTON, BASE_CONTEXT},
    caption::BOUNDS,
    component::{ABSTRACT_BUTTON, COMPONENT, LABEL},
    highlighter::{MODEL_VIEW, view::TO_MODEL},
    label_layout::WITH_COMPONENT,
};
const VIEW: &str = "javax/swing/text/View";
const DOC: &str = "javax/swing/text/Document";
const STYLED: &str = "javax/swing/text/StyledDocument";
const ELEMENT: &str = "javax/swing/text/Element";
const CTX: &str = "javax/accessibility/AccessibleContext";
const COMP: &str = "java/awt/Component";
const STR: &str = "java/lang/String";
const BREAK: &str = "java/text/BreakIterator";
const RECT: &str = "java/awt/Rectangle";
const BIAS: &str = "javax/swing/text/Position$Bias";
const SHAPE: &str = "java/awt/Shape";
const S: &str = "()Ljava/lang/String;";
const E: BlockType = BlockType::Empty;
const R: BlockType = BlockType::Result(PAYLOAD);
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let k = m.name.as_str();
    let button = m.class == ACCESS_BUTTON;
    let owner = if button { ABSTRACT_BUTTON } else { LABEL };
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($n:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($n, $k, $d),
                    matches!($n, DOC | STYLED | ELEMENT | SHAPE),
                )?
                .0,
            )
        };
    }
    macro_rules! stat {
        ($n:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($n, $k, $d), false)?)
        };
    }
    let first = 1 + l.signature(&m.descriptor)?.params.len() as u32;
    let (comp, view, doc) = (first, first + 1, first + 2);
    locals.extend([PAYLOAD; 3]);
    field(
        class,
        read_slot(
            l,
            class,
            m,
            BASE_CONTEXT,
            "component",
            "Ljavax/swing/JComponent;",
        )?,
        0,
        &mut c,
    );
    c.extend([
        LocalTee(comp),
        Call(
            l.string_literal(&"html".encode_utf16().collect::<Vec<_>>())
                .1,
        ),
        call!(
            COMPONENT,
            "getClientProperty",
            "(Ljava/lang/Object;)Ljava/lang/Object;"
        ),
        LocalTee(view),
        RefIsNull,
        If(E),
    ]);
    macro_rules! absent {
        () => {{
            if k == "getIndexAtPoint" {
                c.push(I32Const(-1));
            } else if k == "getCharacterBounds" && button {
                let rect = l.allocate(class, RECT)?;
                c.push(l.new_object(rect));
            } else if k == "getCharCount" {
                c.extend([
                    LocalGet(0),
                    call!(CTX, "getAccessibleName", S),
                    call!(STR, "length", "()I"),
                ]);
            } else {
                c.push(RefNull(NULL_REF));
            }
            c.push(Return);
        }};
    }
    absent!();
    c.extend([
        End,
        LocalGet(view),
        call!(VIEW, "getDocument", "()Ljavax/swing/text/Document;"),
        LocalSet(doc),
    ]);
    if !matches!(k, "getIndexAtPoint" | "getCharacterBounds") {
        let styled = l.classes.load(STYLED)?;
        c.extend([
            Call(l.class_mirror(styled).1),
            LocalGet(doc),
            call!("java/lang/Class", "isInstance", "(Ljava/lang/Object;)Z"),
            I32Eqz,
            If(E),
        ]);
        absent!();
        c.push(End);
    }
    match k {
        "getCharCount" => c.extend([LocalGet(doc), call!(DOC, "getLength", "()I")]),
        "getCharacterAttribute" => {
            c.extend([
                LocalGet(doc),
                LocalGet(1),
                call!(
                    STYLED,
                    "getCharacterElement",
                    "(I)Ljavax/swing/text/Element;"
                ),
                LocalTee(doc),
                RefIsNull,
                If(R),
                RefNull(NULL_REF),
                Else,
                LocalGet(doc),
                call!(
                    ELEMENT,
                    "getAttributes",
                    "()Ljavax/swing/text/AttributeSet;"
                ),
                End,
            ]);
        }
        "getCharacterBounds" | "getIndexAtPoint" => {
            let (rect, res, index) = (first + 3, first + 4, first + 5);
            locals.extend([PAYLOAD, PAYLOAD, ValType::I32]);
            let r = l.allocate(class, RECT)?;
            c.extend([
                l.new_object(r),
                LocalSet(rect),
                LocalGet(comp),
                LocalGet(comp),
                LocalGet(comp),
                call!(COMP, "getFont", "()Ljava/awt/Font;"),
                call!(
                    COMP,
                    "getFontMetrics",
                    "(Ljava/awt/Font;)Ljava/awt/FontMetrics;"
                ),
                LocalGet(comp),
                call!(owner, "getText", S),
                LocalGet(comp),
                call!(COMP, "isEnabled", "()Z"),
                If(R),
                LocalGet(comp),
                call!(owner, "getIcon", "()Ljavax/swing/Icon;"),
                Else,
                LocalGet(comp),
                call!(owner, "getDisabledIcon", "()Ljavax/swing/Icon;"),
                End,
            ]);
            for prop in [
                "getVerticalAlignment",
                "getHorizontalAlignment",
                "getVerticalTextPosition",
                "getHorizontalTextPosition",
            ] {
                c.extend([LocalGet(comp), call!(owner, prop, "()I")]);
            }
            c.extend([
                LocalGet(comp),
                RefNull(NULL_REF),
                stat!(
                    UTILITIES,
                    "calculateInnerArea",
                    "(Ljavax/swing/JComponent;Ljava/awt/Rectangle;)Ljava/awt/Rectangle;"
                ),
                l.new_object(r),
                LocalGet(rect),
                LocalGet(comp),
                call!(owner, "getIconTextGap", "()I"),
                stat!(UTILITIES, "layoutCompoundLabel", WITH_COMPONENT),
                Drop,
            ]);
            if k == "getIndexAtPoint" {
                let contains = call!(RECT, "contains", "(Ljava/awt/Point;)Z");
                let biases = l.classes.load("[Ljavax/swing/text/Position$Bias;")?;
                c.extend([
                    LocalGet(1),
                    RefIsNull,
                    If(E),
                    I32Const(-1),
                    Return,
                    End,
                    LocalGet(rect),
                    LocalGet(1),
                    contains.clone(),
                    I32Eqz,
                    If(E),
                    I32Const(-1),
                    Return,
                    End,
                    LocalGet(view),
                ]);
                let point = l.classes.load("java/awt/Point")?;
                for dim in ["x", "y"] {
                    field(
                        point,
                        read_slot(l, class, m, "java/awt/Point", dim, "I")?,
                        1,
                        &mut c,
                    );
                    c.push(F32ConvertI32S);
                }
                c.extend([
                    LocalGet(rect),
                    I32Const(1),
                    l.new_array(biases),
                    call!(VIEW, "viewToModel", TO_MODEL),
                    LocalSet(index),
                ]);
                for delta in 0..=1 {
                    c.extend([
                        LocalGet(index),
                        I32Const(delta),
                        I32LtS,
                        If(E),
                        I32Const(-1),
                        Return,
                        End,
                        LocalGet(0),
                        LocalGet(index),
                        I32Const(delta),
                        I32Sub,
                        call!(m.class.as_str(), "getCharacterBounds", BOUNDS),
                        LocalTee(res),
                        RefIsNull,
                        I32Eqz,
                        If(E),
                        LocalGet(res),
                        LocalGet(1),
                        contains.clone(),
                        If(E),
                        LocalGet(index),
                        I32Const(delta),
                        I32Sub,
                        Return,
                        End,
                        End,
                    ]);
                }
                c.push(I32Const(-1));
            } else {
                c.extend([
                    LocalGet(1),
                    LocalGet(doc),
                    call!(DOC, "getLength", "()I"),
                    I32GeU,
                    If(E),
                ]);
                absent!();
                c.push(End);
                exceptions::open_catch(&mut c);
                let bias = l.classes.load(BIAS)?;
                c.extend([Call(l.initialize(bias)), LocalGet(view)]);
                for (i, key) in ["Forward", "Backward"].into_iter().enumerate() {
                    let b = l
                        .field(
                            class,
                            m,
                            &FieldRef {
                                class: BIAS.into(),
                                name: key.into(),
                                descriptor: "Ljavax/swing/text/Position$Bias;".into(),
                            },
                            true,
                            false,
                        )?
                        .index;
                    c.extend([LocalGet(1), I32Const(i as i32), I32Add, GlobalGet(b)]);
                }
                c.extend([
                    LocalGet(rect),
                    call!(VIEW, "modelToView", MODEL_VIEW),
                    LocalTee(res),
                    RefIsNull,
                    If(E),
                ]);
                absent!();
                c.extend([
                    End,
                    LocalGet(res),
                    call!(SHAPE, "getBounds", "()Ljava/awt/Rectangle;"),
                    Return,
                ]);
                exceptions::close_catch(&mut c);
                c.extend([
                    LocalTee(res),
                    RefTestNonNull(HeapType::Concrete(
                        l.classes.load("javax/swing/text/BadLocationException")?,
                    )),
                    I32Eqz,
                    If(E),
                    LocalGet(res),
                    Throw(exceptions::TAG),
                    End,
                ]);
                absent!();
            }
        }
        _ => {
            let (len, text, iter, start, end) =
                (first + 3, first + 4, first + 5, first + 6, first + 7);
            locals.extend([ValType::I32, PAYLOAD, PAYLOAD, ValType::I32, ValType::I32]);
            c.extend([
                LocalGet(2),
                LocalGet(doc),
                call!(DOC, "getLength", "()I"),
                LocalTee(len),
                I32GeU,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
            ]);
            exceptions::open_catch(&mut c);
            let get = call!(DOC, "getText", "(II)Ljava/lang/String;");
            let delta = match k {
                "getBeforeIndex" => -1,
                "getAfterIndex" => 1,
                _ => 0,
            };
            c.extend([
                LocalGet(1),
                I32Const(1),
                I32Eq,
                If(E),
                LocalGet(2),
                I32Const(delta),
                I32Add,
                LocalTee(start),
                LocalGet(len),
                I32GeU,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(doc),
                LocalGet(start),
                I32Const(1),
                get.clone(),
                Return,
                End,
                LocalGet(doc),
                I32Const(0),
                LocalGet(len),
                get,
                LocalSet(text),
            ]);
            for (part, factory) in [(2, "getWordInstance"), (3, "getSentenceInstance")] {
                c.extend([
                    LocalGet(1),
                    I32Const(part),
                    I32Eq,
                    If(E),
                    LocalGet(0),
                    call!(CTX, "getLocale", "()Ljava/util/Locale;"),
                    stat!(
                        BREAK,
                        factory,
                        "(Ljava/util/Locale;)Ljava/text/BreakIterator;"
                    ),
                    LocalSet(iter),
                    End,
                ]);
            }
            let follow = call!(BREAK, "following", "(I)I");
            let prev = call!(BREAK, "previous", "()I");
            c.extend([
                LocalGet(iter),
                RefIsNull,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(iter),
                LocalGet(text),
                call!(BREAK, "setText", "(Ljava/lang/String;)V"),
                LocalGet(iter),
                LocalGet(2),
                follow.clone(),
                LocalSet(end),
            ]);
            if delta == 1 {
                c.extend([
                    LocalGet(end),
                    LocalTee(start),
                    LocalGet(len),
                    I32GeU,
                    If(E),
                    RefNull(NULL_REF),
                    Return,
                    End,
                    LocalGet(iter),
                    LocalGet(start),
                    follow,
                    LocalTee(end),
                    LocalGet(len),
                    I32GeU,
                    If(E),
                    RefNull(NULL_REF),
                    Return,
                    End,
                ]);
            } else {
                if delta < 0 {
                    c.extend([LocalGet(iter), prev.clone(), LocalSet(end)]);
                }
                c.extend([
                    LocalGet(iter),
                    prev,
                    LocalTee(start),
                    I32Const(0),
                    I32LtS,
                    If(E),
                    RefNull(NULL_REF),
                    Return,
                    End,
                ]);
            }
            c.extend([
                LocalGet(text),
                LocalGet(start),
                LocalGet(end),
                call!(STR, "substring", "(II)Ljava/lang/String;"),
                Return,
            ]);
            exceptions::close_catch(&mut c);
            c.extend([
                LocalTee(text),
                RefTestNonNull(HeapType::Concrete(
                    l.classes.load("javax/swing/text/BadLocationException")?,
                )),
                I32Eqz,
                If(E),
                LocalGet(text),
                Throw(exceptions::TAG),
                End,
                RefNull(NULL_REF),
            ]);
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
