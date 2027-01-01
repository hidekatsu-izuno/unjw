//! Query the active TextUI's root view in the allocation inside the border.
use super::*;
use unjw_swing::api::{UTILITIES, caret::BIAS_TYPE, highlighter as h, jlist::BIAS, text::BASE_DOC};
const RECT: &str = "java/awt/Rectangle";
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
    next: u32,
) -> Result<Body> {
    let single = m.name == "getCharacterBounds";
    let doc = next + 1;
    let ui = next + 2;
    let rect = next + 3;
    let root = next + 4;
    let bounds = next + 5;
    let ex = next + 6;
    let base = l.classes.load(BASE_DOC)?;
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($o, $k, $d),
                    matches!($o, DOC | "java/awt/Shape"),
                )?
                .0,
            )
        };
    }
    macro_rules! guard {
        () => {
            c.extend([If(EMPTY), RefNull(NULL_REF), Return, End])
        };
    }
    macro_rules! lock {
        ($op:expr) => {
            c.extend([
                LocalGet(doc),
                RefTestNonNull(HeapType::Concrete(base)),
                If(EMPTY),
                LocalGet(doc),
                call!(BASE_DOC, $op, "()V"),
                End,
            ])
        };
    }
    macro_rules! bias {
        ($name:expr) => {{
            let id = l.classes.load(BIAS)?;
            let idx = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: BIAS.into(),
                        name: $name.into(),
                        descriptor: BIAS_TYPE.into(),
                    },
                    true,
                    false,
                )?
                .index;
            c.extend([Call(l.initialize(id)), GlobalGet(idx)]);
        }};
    }
    c.extend([
        LocalGet(next),
        call!(TEXT_COMPONENT, "getDocument", GET_DOC),
        LocalSet(doc),
    ]);
    for arg in 1..next {
        c.extend([
            LocalGet(arg),
            LocalGet(doc),
            call!(DOC, "getLength", "()I"),
            I32GeU,
        ]);
        guard!();
    }
    if !single {
        c.extend([LocalGet(1), LocalGet(2), I32GtS]);
        guard!();
    }
    c.extend([
        LocalGet(next),
        call!(TEXT_COMPONENT, "getUI", h::GET_TEXT_UI),
        LocalTee(ui),
        RefIsNull,
    ]);
    guard!();
    for k in ["getWidth", "getHeight"] {
        c.extend([
            LocalGet(next),
            call!("java/awt/Component", k, "()I"),
            I32Const(0),
            I32LeS,
        ]);
        guard!();
    }
    c.extend([
        LocalGet(next),
        RefNull(NULL_REF),
        Call(l.call(
            class,
            &method(
                UTILITIES,
                "calculateInnerArea",
                "(Ljavax/swing/JComponent;Ljava/awt/Rectangle;)Ljava/awt/Rectangle;",
            ),
            false,
        )?),
        LocalSet(rect),
    ]);
    lock!("readLock");
    c.extend([
        Block(EMPTY),
        Block(BlockType::Result(PAYLOAD)),
        TryTable(
            EMPTY,
            std::borrow::Cow::Borrowed(&[wasm_encoder::Catch::One {
                tag: exceptions::TAG,
                label: 0,
            }]),
        ),
        LocalGet(ui),
        LocalGet(next),
        call!(
            laf::TEXT_DELEGATE,
            "getRootView",
            "(Ljavax/swing/text/JTextComponent;)Ljavax/swing/text/View;"
        ),
        LocalTee(root),
        RefIsNull,
        I32Eqz,
        If(EMPTY),
    ]);
    if single {
        let r = l.classes.load(RECT)?;
        c.push(LocalGet(root));
        for key in ["width", "height"] {
            field(r, read_slot(l, class, m, RECT, key, "I")?, rect, &mut c);
            c.push(F32ConvertI32S);
        }
        c.push(call!(h::VIEW, "setSize", "(FF)V"));
    }
    c.extend([LocalGet(root), LocalGet(1)]);
    bias!("Forward");
    if single {
        c.extend([LocalGet(1), I32Const(1), I32Add]);
    } else {
        c.push(LocalGet(2));
    }
    bias!("Backward");
    c.extend([
        LocalGet(rect),
        call!(h::VIEW, "modelToView", h::MODEL_VIEW),
        LocalTee(bounds),
        RefTestNonNull(HeapType::Concrete(l.classes.load(RECT)?)),
        I32Eqz,
        If(EMPTY),
        LocalGet(bounds),
        call!("java/awt/Shape", "getBounds", "()Ljava/awt/Rectangle;"),
        LocalSet(bounds),
        End,
        End,
        Br(2),
        End,
        Unreachable,
        End,
        LocalSet(ex),
        End,
    ]);
    lock!("readUnlock");
    c.extend([LocalGet(ex), RefIsNull, I32Eqz, If(EMPTY), LocalGet(ex)]);
    let bad = l.classes.load("javax/swing/text/BadLocationException")?;
    l.type_test(bad, &mut c);
    c.extend([
        If(EMPTY),
        RefNull(NULL_REF),
        Return,
        End,
        LocalGet(ex),
        Throw(exceptions::TAG),
        End,
        LocalGet(bounds),
        End,
    ]);
    Ok(Body::new(vec![PAYLOAD; 7], c))
}
