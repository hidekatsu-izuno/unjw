use super::*;
use tv::{delegates as ui, flow as f, updates as u};
use unjw_swing::api::{caret, editor_kit as ek, highlighter as hl, text, text_keys as keys};
const EVENT: &str = "java/beans/PropertyChangeEvent";
const WATCH: &str = "(Ljava/beans/PropertyChangeListener;)V";
const DOCUMENT: &str = "(Ljavax/swing/event/DocumentListener;)V";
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
    macro_rules! owner {
        () => {
            get!("this$0", ui::UI_TYPE)
        };
    }
    macro_rules! editor {
        () => {
            c.extend([
                LocalGet(0),
                call!(f::BASIC_UI, "getComponent", f::COMPONENT),
            ])
        };
    }
    macro_rules! check {
        ($key:expr) => {
            c.extend([
                lit!($key),
                LocalGet(2),
                call!(STRING, "equals", "(Ljava/lang/Object;)Z"),
            ])
        };
    }
    if k == "propertyChange" {
        locals.push(PAYLOAD);
        c.extend([
            LocalGet(1),
            call!(EVENT, "getPropertyName", f::STRING),
            LocalSet(2),
        ]);
    }
    match (n, k) {
        (u::HANDLER, "<init>") => put!("this$0", ui::UI_TYPE, LocalGet(1)),
        // Subclass listener hooks are independent of the document handler.
        (f::BASIC_UI, "installListeners" | "uninstallListeners") => {}
        (f::BASIC_UI, "createKeymap") => {
            locals.extend([PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(0),
                call!(n, "getKeymapName", f::STRING),
                LocalTee(1),
                stat!(text::TEXT_COMPONENT, "getKeymap", keys::BY_NAME),
                LocalTee(2),
                RefIsNull,
                If(EMPTY),
                LocalGet(1),
                lit!("default"),
                stat!(text::TEXT_COMPONENT, "getKeymap", keys::BY_NAME),
                stat!(text::TEXT_COMPONENT, "addKeymap", keys::ADD_MAP),
                LocalSet(2),
                End,
                LocalGet(2),
            ]);
        }
        (f::BASIC_UI, "installKeyboardActions" | "uninstallKeyboardActions") => {
            editor!();
            if k == "installKeyboardActions" {
                c.extend([
                    LocalGet(0),
                    call!(n, "createKeymap", "()Ljavax/swing/text/Keymap;"),
                ]);
            } else {
                c.push(RefNull(NULL_REF));
            }
            c.push(call!(text::TEXT_COMPONENT, "setKeymap", keys::WRAP_INIT));
        }
        (f::BASIC_UI, "installDefaults" | "uninstallDefaults") => {
            locals.push(PAYLOAD);
            let add = k == "installDefaults";
            let resource = l.classes.load("javax/swing/plaf/UIResource")?;
            if add {
                // A PlainView can be sized immediately after installation,
                // before the first paint has supplied graphics metrics.
                editor!();
                c.extend([call!(AWT, "getFont", tv::FONT), LocalTee(1)]);
                l.type_test(resource, &mut c);
                c.extend([
                    LocalGet(1),
                    RefIsNull,
                    I32Or,
                    If(EMPTY),
                    LocalGet(0),
                    call!(n, "getPropertyPrefix", f::STRING),
                    lit!(".font"),
                    call!(STRING, "concat", "(Ljava/lang/String;)Ljava/lang/String;"),
                    stat!(
                        "javax/swing/UIManager",
                        "getFont",
                        "(Ljava/lang/Object;)Ljava/awt/Font;"
                    ),
                    LocalTee(1),
                    RefIsNull,
                    If(EMPTY),
                ]);
                let font = "javax/swing/plaf/FontUIResource";
                let id = l.allocate(class, font)?;
                let new_font = l
                    .construct(
                        class,
                        &method(font, "<init>", "(Ljava/lang/String;II)V"),
                        id,
                        id,
                    )?
                    .context("text UI font")?;
                c.extend([
                    l.new_object(id),
                    LocalTee(1),
                    lit!("Dialog"),
                    I32Const(0),
                    I32Const(12),
                    Call(new_font),
                    End,
                ]);
                editor!();
                c.extend([
                    LocalGet(1),
                    call!(AWT, "setFont", "(Ljava/awt/Font;)V"),
                    End,
                ]);
            }
            for (getter, create, setter, read, write) in [
                (
                    "getCaret",
                    "createCaret",
                    "setCaret",
                    caret::GET,
                    caret::SET,
                ),
                (
                    "getHighlighter",
                    "createHighlighter",
                    "setHighlighter",
                    hl::GET,
                    hl::SET,
                ),
            ] {
                editor!();
                c.extend([call!(text::TEXT_COMPONENT, getter, read), LocalTee(1)]);
                l.type_test(resource, &mut c);
                if add {
                    c.extend([LocalGet(1), RefIsNull, I32Or]);
                }
                c.push(If(EMPTY));
                editor!();
                if add {
                    c.extend([LocalGet(0), call!(n, create, read)]);
                } else {
                    c.push(RefNull(NULL_REF));
                }
                c.extend([call!(text::TEXT_COMPONENT, setter, write), End]);
            }
        }
        (f::BASIC_UI, "attachHandler" | "detachHandler") => {
            let add = k == "attachHandler";
            locals.push(PAYLOAD);
            if add {
                let ty = l.allocate(class, u::HANDLER)?;
                let init = l
                    .construct(class, &method(u::HANDLER, "<init>", ui::ROOT_INIT), ty, ty)?
                    .context("text UI update handler")?;
                c.extend([l.new_object(ty), LocalTee(1), LocalGet(0), Call(init)]);
                put!("handler", u::TYPE, LocalGet(1));
            } else {
                get!("handler", u::TYPE);
                c.extend([LocalTee(1), RefIsNull, If(EMPTY), Return, End]);
            }
            editor!();
            c.extend([
                LocalGet(1),
                call!(
                    AWT,
                    if add {
                        "addPropertyChangeListener"
                    } else {
                        "removePropertyChangeListener"
                    },
                    WATCH
                ),
            ]);
            editor!();
            c.extend([
                call!(text::TEXT_COMPONENT, "getDocument", GET_DOC),
                LocalGet(1),
                call!(
                    DOC,
                    if add {
                        "addDocumentListener"
                    } else {
                        "removeDocumentListener"
                    },
                    DOCUMENT
                ),
            ]);
            if !add {
                put!("handler", u::TYPE, RefNull(NULL_REF));
            }
        }
        (u::HANDLER, "propertyChange") => {
            locals.push(PAYLOAD);
            check!("document");
            c.push(If(EMPTY));
            for (getter, operation) in [
                ("getOldValue", "removeDocumentListener"),
                ("getNewValue", "addDocumentListener"),
            ] {
                c.extend([
                    LocalGet(1),
                    call!(EVENT, getter, "()Ljava/lang/Object;"),
                    LocalTee(3),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(3),
                    LocalGet(0),
                    call!(DOC, operation, DOCUMENT),
                    End,
                ]);
            }
            put!("i18n", "Z", I32Const(0));
            owner!();
            c.extend([
                RefNull(NULL_REF),
                call!(f::BASIC_UI, "setView", v::SET_PARENT),
            ]);
            owner!();
            c.extend([
                LocalGet(1),
                call!(f::BASIC_UI, "propertyChange", u::PROPERTY),
            ]);
            owner!();
            c.extend([call!(f::BASIC_UI, "modelChanged", "()V"), Return, End]);
            check!("font");
            check!("componentOrientation");
            c.push(I32Or);
            check!("editable");
            c.extend([I32Or, If(EMPTY)]);
            owner!();
            c.extend([call!(f::BASIC_UI, "modelChanged", "()V"), End]);
            owner!();
            c.extend([
                LocalGet(1),
                call!(f::BASIC_UI, "propertyChange", u::PROPERTY),
            ]);
        }
        (f::BASIC_UI, "propertyChange") => {
            locals.extend([PAYLOAD, I]);
            check!("caretWidth");
            c.extend([
                If(EMPTY),
                LocalGet(1),
                call!(EVENT, "getNewValue", "()Ljava/lang/Object;"),
                LocalTee(3),
                RefTestNonNull(HeapType::Concrete(l.classes.load("java/lang/Number")?)),
                If(EMPTY),
                LocalGet(3),
                call!("java/lang/Number", "intValue", "()I"),
                LocalTee(4),
                I32Const(0),
                I32GeS,
                If(EMPTY),
            ]);
            put!("caretMargin", "I", LocalGet(4));
            c.extend([End, End, End]);
        }
        (ui::AREA, "propertyChange") => {
            c.extend([
                LocalGet(0),
                LocalGet(1),
                direct!(f::BASIC_UI, k, u::PROPERTY),
            ]);
            check!("lineWrap");
            check!("wrapStyleWord");
            c.push(I32Or);
            check!("tabSize");
            c.extend([
                I32Or,
                If(EMPTY),
                LocalGet(0),
                call!(f::BASIC_UI, "modelChanged", "()V"),
                End,
            ]);
        }
        (u::HANDLER, _) => {
            locals.extend([PAYLOAD, PAYLOAD, I]);
            if k == "insertUpdate" {
                c.extend([
                    LocalGet(1),
                    Call(
                        l.virtual_call(
                            class,
                            &method("javax/swing/event/DocumentEvent", "getDocument", GET_DOC),
                            true,
                        )?
                        .0,
                    ),
                    lit!("i18n"),
                    call!(DOC, "getProperty", "(Ljava/lang/Object;)Ljava/lang/Object;"),
                    LocalTee(2),
                    RefTestNonNull(HeapType::Concrete(l.classes.load("java/lang/Boolean")?)),
                    If(EMPTY),
                    LocalGet(2),
                    call!("java/lang/Boolean", "booleanValue", "()Z"),
                    LocalTee(4),
                ]);
                get!("i18n", "Z");
                c.extend([I32Ne, If(EMPTY)]);
                put!("i18n", "Z", LocalGet(4));
                owner!();
                c.extend([call!(f::BASIC_UI, "modelChanged", "()V"), Return, End, End]);
            }
            owner!();
            c.extend([
                RefNull(NULL_REF),
                call!(f::BASIC_UI, "getRootView", f::ROOT),
                LocalTee(2),
                LocalGet(1),
            ]);
            owner!();
            c.extend([
                call!(f::BASIC_UI, "getVisibleEditorRect", BOUNDS),
                LocalGet(2),
                call!(VIEW, "getViewFactory", ek::FACTORY),
                call!(VIEW, k, v::UPDATE),
            ]);
        }
        _ => bail!("text update {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
