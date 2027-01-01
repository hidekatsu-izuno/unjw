//! The accessible action index addresses the component's current action
//! array. Calls target the application-provided Action and Document objects.
use super::*;
use unjw_swing::api::{
    ACTION_API,
    editor_kit::ACTIONS,
    styled,
    text::ELEMENT,
    text_actions::{ARRAY, PERFORM},
};
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
    next: u32,
) -> Result<Body> {
    let k = m.name.as_str();
    let mut locals = vec![PAYLOAD];
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($o, $k, $d),
                    matches!(
                        $o,
                        ACTION_API | DOC | ELEMENT | "javax/swing/text/StyledDocument"
                    ),
                )?
                .0,
            )
        };
    }
    match k {
        "getAccessibleAction" => c.push(LocalGet(0)),
        "getAccessibleActionDescription" | "getAccessibleActionCount" | "doAccessibleAction" => {
            let array = l.classes.load(ARRAY)?;
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(next),
                call!(TEXT_COMPONENT, "getActions", ACTIONS),
                LocalTee(next + 1),
                cast(array),
                ArrayLen,
            ]);
            if k != "getAccessibleActionCount" {
                let run = k == "doAccessibleAction";
                c.extend([
                    LocalGet(1),
                    I32LeU,
                    If(EMPTY),
                    if run { I32Const(0) } else { RefNull(NULL_REF) },
                    Return,
                    End,
                    LocalGet(next + 1),
                    cast(array),
                    LocalGet(1),
                    ArrayGet(array),
                ]);
                if run {
                    locals.push(PAYLOAD);
                    super::super::action_event::create(
                        l,
                        class,
                        &mut c,
                        next,
                        next + 1,
                        next + 2,
                        [RefNull(NULL_REF)],
                    )?;
                    c.extend([
                        LocalGet(next + 1),
                        call!(ACTION_API, "actionPerformed", PERFORM),
                        I32Const(1),
                    ]);
                } else {
                    c.extend([
                        Call(
                            l.string_literal(&"Name".encode_utf16().collect::<Vec<_>>())
                                .1,
                        ),
                        call!(
                            ACTION_API,
                            "getValue",
                            "(Ljava/lang/String;)Ljava/lang/Object;"
                        ),
                    ]);
                }
            }
        }
        "getCharacterAttribute" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(next),
                call!(TEXT_COMPONENT, "getDocument", GET_DOC),
                call!(DOC, "getDefaultRootElement", "()Ljavax/swing/text/Element;"),
                LocalSet(next + 1),
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(next + 1),
                call!(ELEMENT, "isLeaf", "()Z"),
                BrIf(1),
                LocalGet(next + 1),
                LocalGet(next + 1),
                LocalGet(1),
                call!(ELEMENT, "getElementIndex", "(I)I"),
                call!(ELEMENT, "getElement", "(I)Ljavax/swing/text/Element;"),
                LocalSet(next + 1),
                Br(0),
                End,
                End,
                LocalGet(next + 1),
                call!(
                    ELEMENT,
                    "getAttributes",
                    "()Ljavax/swing/text/AttributeSet;"
                ),
            ]);
        }
        "setAttributes" => {
            let doc = "javax/swing/text/StyledDocument";
            let id = l.classes.load(doc)?;
            c.extend([
                LocalGet(next),
                call!(TEXT_COMPONENT, "getDocument", GET_DOC),
                LocalTee(next),
            ]);
            l.type_test(id, &mut c);
            c.extend([
                If(EMPTY),
                LocalGet(next),
                LocalGet(1),
                LocalGet(2),
                LocalGet(1),
                I32Sub,
                LocalGet(3),
                I32Const(1),
                call!(doc, "setCharacterAttributes", styled::SET_ATTR),
                End,
            ]);
        }
        "cut" | "paste" => {
            c.extend([LocalGet(next), LocalGet(1)]);
            if k == "cut" {
                c.extend([LocalGet(2), call!(TEXT_COMPONENT, "select", "(II)V")]);
            } else {
                c.push(call!(TEXT_COMPONENT, "setCaretPosition", "(I)V"));
            }
            c.extend([LocalGet(next), call!(TEXT_COMPONENT, k, "()V")]);
        }
        "getIndexAtPoint" => c.extend([
            LocalGet(1),
            RefIsNull,
            If(EMPTY),
            I32Const(-1),
            Return,
            End,
            LocalGet(next),
            LocalGet(1),
            call!(TEXT_COMPONENT, "viewToModel", "(Ljava/awt/Point;)I"),
        ]),
        "getCharacterBounds" | "getTextBounds" => return super::bounds::bind(l, class, m, c, next),
        _ => return super::events::bind(l, class, m, c, next),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
