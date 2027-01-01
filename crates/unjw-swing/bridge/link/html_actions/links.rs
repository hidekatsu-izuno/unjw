use super::*;
use unjw_swing::api::{
    caret::BIAS_TYPE,
    events::{HYPER, HYPER_DESC, HYPER_KIND},
    highlighter::GET_TEXT_UI,
    html_event::HYPER_INIT,
    jlist::BIAS,
    laf::TEXT_DELEGATE,
};
const MOUSE: &str = "java/awt/event/MouseEvent";
const URL: &str = "java/net/URL";
const BIASES: &str = "[Ljavax/swing/text/Position$Bias;";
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
            Call(
                l.virtual_call(class, &method($t, $k, $d), matches!($t, ELEMENT | ATTR))?
                    .0,
            )
        };
    }
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(
                class,
                read_slot(l, class, m, action::LINK, $k, $d)?,
                0,
                &mut c,
            )
        };
    }
    macro_rules! put {
        ($k:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, action::LINK, $k, $d)?),
            ])
        };
    }
    macro_rules! event {
        ($name:expr) => {{
            global(l, class, m, HYPER_KIND, $name, HYPER_DESC, &mut c)?;
            c.push(call!(action::LINK, "fireLink", action::EVENT));
        }};
    }
    match k {
        "<init>" | "mouseDragged" => {}
        "viewToModel" => c.extend([
            LocalGet(0),
            call!(TEXT_COMPONENT, "getUI", GET_TEXT_UI),
            LocalGet(0),
            LocalGet(1),
            call!(
                TEXT_DELEGATE,
                k,
                "(Ljavax/swing/text/JTextComponent;Ljava/awt/Point;)I"
            ),
        ]),
        "doesElementContainLocation" => {
            const RECT: &str = "java/awt/Rectangle";
            const MODEL: &str = "(Ljavax/swing/text/JTextComponent;ILjavax/swing/text/Position$Bias;)Ljava/awt/Rectangle;";
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(2),
                RefIsNull,
                LocalGet(3),
                I32Const(0),
                I32LeS,
                I32Or,
                If(E),
                I32Const(1),
                Return,
                End,
                LocalGet(2),
                call!(ELEMENT, "getStartOffset", "()I"),
                LocalGet(3),
                I32Ne,
                If(E),
                I32Const(1),
                Return,
                End,
                Block(BlockType::Result(PAYLOAD)),
                TryTable(
                    E,
                    std::borrow::Cow::Borrowed(&[wasm_encoder::Catch::One {
                        tag: exceptions::TAG,
                        label: 0,
                    }]),
                ),
                LocalGet(1),
                call!(TEXT_COMPONENT, "getUI", GET_TEXT_UI),
                LocalTee(6),
                LocalGet(1),
                LocalGet(3),
            ]);
            global(l, class, m, BIAS, "Forward", BIAS_TYPE, &mut c)?;
            c.extend([
                call!(TEXT_DELEGATE, "modelToView", MODEL),
                LocalTee(7),
                RefIsNull,
                If(E),
                I32Const(0),
                Return,
                End,
                LocalGet(6),
                LocalGet(1),
                LocalGet(2),
                call!(ELEMENT, "getEndOffset", "()I"),
            ]);
            global(l, class, m, BIAS, "Backward", BIAS_TYPE, &mut c)?;
            c.extend([
                call!(TEXT_DELEGATE, "modelToView", MODEL),
                LocalTee(8),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(7),
                LocalGet(8),
                call!(RECT, "add", "(Ljava/awt/Rectangle;)V"),
                End,
                LocalGet(7),
                LocalGet(4),
                LocalGet(5),
                call!(RECT, "contains", "(II)Z"),
                Return,
                End,
                Unreachable,
                End,
                LocalTee(8),
                RefTestNonNull(HeapType::Concrete(l.classes.load(text::BAD)?)),
                I32Eqz,
                If(E),
                LocalGet(8),
                Throw(exceptions::TAG),
                End,
                I32Const(1),
            ]);
        }
        "lookupHref" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(1),
                RefIsNull,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(1),
                call!(ELEMENT, "getAttributes", PARENT),
            ]);
            global(l, class, m, h::TAG, "A", h::TAG_TYPE, &mut c)?;
            c.extend([
                call!(ATTR, "getAttribute", GET),
                LocalTee(2),
                RefIsNull,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(2),
            ]);
            global(l, class, m, h::ATTRIBUTE, "HREF", h::ATTRIBUTE_TYPE, &mut c)?;
            c.push(call!(ATTR, "getAttribute", GET));
        }
        "resolveHref" => {
            locals.push(PAYLOAD);
            let id = l.allocate(class, URL)?;
            let init = l
                .construct(
                    class,
                    &method(URL, "<init>", "(Ljava/net/URL;Ljava/lang/String;)V"),
                    id,
                    id,
                )?
                .context("hyperlink URL")?;
            c.extend([
                Block(BlockType::Result(PAYLOAD)),
                TryTable(
                    E,
                    std::borrow::Cow::Borrowed(&[wasm_encoder::Catch::One {
                        tag: exceptions::TAG,
                        label: 0,
                    }]),
                ),
                l.new_object(id),
                LocalTee(3),
                LocalGet(1),
                call!(DOC, "getBase", "()Ljava/net/URL;"),
                LocalGet(2),
                Call(init),
                LocalGet(3),
                Return,
                End,
                Unreachable,
                End,
                LocalTee(3),
                RefTestNonNull(HeapType::Concrete(
                    l.classes.load("java/net/MalformedURLException")?,
                )),
                I32Eqz,
                If(E),
                LocalGet(3),
                Throw(exceptions::TAG),
                End,
                RefNull(NULL_REF),
            ]);
        }
        "fireLink" => {
            locals.push(PAYLOAD);
            let id = l.allocate(class, HYPER)?;
            let ctor = l
                .construct(class, &method(HYPER, "<init>", HYPER_INIT), id, id)?
                .context("hyperlink event")?;
            c.extend([
                l.new_object(id),
                LocalTee(7),
                LocalGet(1),
                LocalGet(6),
                LocalGet(0),
                LocalGet(2),
                LocalGet(3),
                call!(action::LINK, "resolveHref", action::RESOLVE),
                LocalGet(3),
                LocalGet(4),
                LocalGet(5),
                Call(ctor),
                LocalGet(1),
                LocalGet(7),
                call!(
                    PANE,
                    "fireHyperlinkUpdate",
                    "(Ljavax/swing/event/HyperlinkEvent;)V"
                ),
            ]);
        }
        "activateLink" if m.descriptor == action::LINK_ACTION => c.extend([
            LocalGet(0),
            LocalGet(1),
            LocalGet(2),
            RefNull(NULL_REF),
            call!(action::LINK, k, action::CLICK),
        ]),
        "activateLink" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(2),
                call!(TEXT_COMPONENT, "getDocument", text::GET_DOC),
                LocalTee(4),
                RefTestNonNull(HeapType::Concrete(l.classes.load(DOC)?)),
                I32Eqz,
                If(E),
                Return,
                End,
                LocalGet(0),
                LocalGet(4),
                LocalGet(1),
                call!(DOC, "getCharacterElement", GET_LINE),
                LocalTee(5),
                call!(action::LINK, "lookupHref", action::HREF),
                LocalSet(6),
            ]);
            put!("href", STR, LocalGet(6));
            c.extend([
                LocalGet(6),
                RefIsNull,
                If(E),
                Return,
                End,
                LocalGet(0),
                LocalGet(2),
                LocalGet(4),
                LocalGet(6),
                LocalGet(5),
                LocalGet(3),
            ]);
            event!("ACTIVATED");
        }
        "mouseClicked" | "mouseMoved" => {
            locals.extend([PAYLOAD, I]);
            c.extend([
                LocalGet(1),
                call!("java/util/EventObject", "getSource", "()Ljava/lang/Object;"),
                LocalTee(2),
                call!(COMPONENT, "isEnabled", "()Z"),
                I32Eqz,
                If(E),
                Return,
                End,
            ]);
            if k == "mouseClicked" {
                c.extend([
                    LocalGet(2),
                    call!(TEXT_COMPONENT, "isEditable", "()Z"),
                    If(E),
                    Return,
                    End,
                    LocalGet(1),
                    Call(l.call(
                        class,
                        &method(
                            "javax/swing/SwingUtilities",
                            "isLeftMouseButton",
                            "(Ljava/awt/event/MouseEvent;)Z",
                        ),
                        false,
                    )?),
                    I32Eqz,
                    If(E),
                    Return,
                    End,
                    LocalGet(2),
                    LocalGet(1),
                    call!(MOUSE, "getPoint", "()Ljava/awt/Point;"),
                    call!(TEXT_COMPONENT, "viewToModel", action::VIEW),
                    LocalTee(3),
                    I32Const(0),
                    I32GeS,
                    If(E),
                    LocalGet(0),
                    LocalGet(3),
                    LocalGet(2),
                    LocalGet(1),
                    call!(action::LINK, "activateLink", action::CLICK),
                    End,
                ]);
            } else {
                locals.extend([
                    PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD,
                ]);
                let array = l.classes.load(BIASES)?;
                c.extend([LocalGet(2),call!(PANE,"getEditorKit",editor_kit::GET_KIT),LocalTee(4),call!(KIT,"getDefaultCursor","()Ljava/awt/Cursor;"),LocalSet(5),
                    Block(E),LocalGet(2),call!(TEXT_COMPONENT,"isEditable","()Z"),BrIf(0),I32Const(1),l.new_array(array),LocalSet(6),
                    LocalGet(2),call!(TEXT_COMPONENT,"getUI",GET_TEXT_UI),LocalGet(2),LocalGet(1),call!(MOUSE,"getPoint","()Ljava/awt/Point;"),LocalGet(6),
                    call!(TEXT_DELEGATE,"viewToModel","(Ljavax/swing/text/JTextComponent;Ljava/awt/Point;[Ljavax/swing/text/Position$Bias;)I"),
                    LocalTee(3),I32Const(0),I32LtS,BrIf(0),LocalGet(6),cast(array),I32Const(0),ArrayGet(array)]);
                global(l, class, m, BIAS, "Backward", BIAS_TYPE, &mut c)?;
                c.extend([
                    RefEq,
                    LocalGet(3),
                    I32Const(0),
                    I32GtS,
                    I32And,
                    If(E),
                    LocalGet(3),
                    I32Const(1),
                    I32Sub,
                    LocalSet(3),
                    End,
                    LocalGet(2),
                    call!(TEXT_COMPONENT, "getDocument", text::GET_DOC),
                    LocalTee(7),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(DOC)?)),
                    I32Eqz,
                    BrIf(0),
                    LocalGet(7),
                    LocalGet(3),
                    call!(DOC, "getCharacterElement", GET_LINE),
                    LocalSet(8),
                ]);
                c.extend([
                    LocalGet(0),
                    LocalGet(2),
                    LocalGet(8),
                    LocalGet(3),
                    LocalGet(1),
                    call!(MOUSE, "getX", "()I"),
                    LocalGet(1),
                    call!(MOUSE, "getY", "()I"),
                    call!(action::LINK, "doesElementContainLocation", action::HIT),
                    I32Eqz,
                    If(E),
                    RefNull(NULL_REF),
                    LocalSet(8),
                    End,
                ]);
                get!("curElem", NODE);
                c.extend([LocalTee(9), LocalGet(8), RefEq, If(E), Return, End]);
                put!("curElem", NODE, LocalGet(8));
                c.extend([
                    LocalGet(0),
                    LocalGet(8),
                    call!(action::LINK, "lookupHref", action::HREF),
                    LocalTee(10),
                ]);
                get!("href", STR);
                c.extend([RefEq, If(E), Return, End]);
                get!("href", STR);
                c.extend([
                    LocalTee(6),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(0),
                    LocalGet(2),
                    LocalGet(7),
                    LocalGet(6),
                    LocalGet(9),
                    LocalGet(1),
                ]);
                event!("EXITED");
                c.extend([
                    End,
                    LocalGet(10),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(0),
                    LocalGet(2),
                    LocalGet(7),
                    LocalGet(10),
                    LocalGet(8),
                    LocalGet(1),
                ]);
                event!("ENTERED");
                c.extend([
                    LocalGet(4),
                    call!(KIT, "getLinkCursor", "()Ljava/awt/Cursor;"),
                    LocalSet(5),
                    End,
                ]);
                put!("href", STR, LocalGet(10));
                c.extend([
                    End,
                    LocalGet(2),
                    call!(COMPONENT, "getCursor", "()Ljava/awt/Cursor;"),
                    LocalGet(5),
                    RefEq,
                    I32Eqz,
                    If(E),
                    LocalGet(2),
                    LocalGet(5),
                    call!(COMPONENT, "setCursor", "(Ljava/awt/Cursor;)V"),
                    End,
                ]);
            }
        }
        _ => bail!("unknown HTML link operation {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
