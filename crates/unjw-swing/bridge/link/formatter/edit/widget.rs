//! Track document changes independently of edit validity. Losing focus may
//! commit, restore the last value, or leave the input untouched.
use super::*;
use unjw_swing::api::laf;
const EVENT: &str = "java/awt/event/InputMethodEvent";
const FOCUS: &str = "java/awt/event/FocusEvent";
const CI: &str = "java/text/CharacterIterator";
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
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(class, &method($o, $k, $d), matches!($o, text::DOC | CI))?
                    .0,
            )
        };
    }
    macro_rules! get {
        ($key:expr,$d:expr) => {
            field(class, read_slot(l, class, m, n, $key, $d)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($key:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, n, $key, $d)?),
            ])
        };
    }
    macro_rules! parent {
        () => {
            c.extend([
                LocalGet(0),
                LocalGet(1),
                Call(l.special_call(class, &method(INPUT, k, d), false)?.0),
            ])
        };
    }
    match k {
        "<init>" => put!("field", FIELD_TYPE, LocalGet(1)),
        "changedUpdate" => {}
        "insertUpdate" | "removeUpdate" => {
            get!("field", FIELD_TYPE);
            c.extend([I32Const(1), call!(FORMATTED, "setEdited", "(Z)V")]);
        }
        "isEdited" => get!("edited", "Z"),
        "setEdited" => put!("edited", "Z", LocalGet(1)),
        "invalidEdit" => c.extend([
            Call(l.call(
                class,
                &method(laf::MANAGER, "getLookAndFeel", laf::GET_LAF),
                false,
            )?),
            LocalGet(0),
            call!(laf::LAF, "provideErrorFeedback", "(Ljava/awt/Component;)V"),
        ]),
        "setDocument" => {
            locals.extend([PAYLOAD; 2]);
            let id = l.allocate(class, x::HANDLER)?;
            let init = l
                .construct(class, &method(x::HANDLER, "<init>", INSTALL), id, id)?
                .context("field document listener")?;
            get!("documentListener", x::DOC_HANDLER);
            c.extend([
                LocalTee(2),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(0),
                call!(TEXT_COMPONENT, "getDocument", text::GET_DOC),
                LocalTee(3),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(3),
                LocalGet(2),
                call!(
                    text::DOC,
                    "removeDocumentListener",
                    "(Ljavax/swing/event/DocumentListener;)V"
                ),
                End,
                End,
            ]);
            parent!();
            c.extend([
                LocalGet(2),
                RefIsNull,
                If(EMPTY),
                l.new_object(id),
                LocalTee(2),
                LocalGet(0),
                Call(init),
            ]);
            put!("documentListener", x::DOC_HANDLER, LocalGet(2));
            c.extend([
                End,
                LocalGet(1),
                LocalGet(2),
                call!(
                    text::DOC,
                    "addDocumentListener",
                    "(Ljavax/swing/event/DocumentListener;)V"
                ),
            ]);
        }
        "processInputMethodEvent" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet(1),
                call!(
                    EVENT,
                    "getText",
                    "()Ljava/text/AttributedCharacterIterator;"
                ),
                LocalTee(2),
                RefIsNull,
                If(BlockType::Result(I)),
                I32Const(0),
                Else,
                LocalGet(2),
                call!(CI, "getEndIndex", "()I"),
                LocalGet(2),
                call!(CI, "getBeginIndex", "()I"),
                I32Sub,
                LocalGet(1),
                call!(EVENT, "getCommittedCharacterCount", "()I"),
                I32GtS,
                End,
                store(class, slot(l, class, m, n, "composedTextExists", "Z")?),
            ]);
            parent!();
        }
        "processFocusEvent" => {
            locals.extend([I, PAYLOAD]);
            parent!();
            c.extend([
                LocalGet(1),
                call!(FOCUS, "isTemporary", "()Z"),
                If(EMPTY),
                Return,
                End,
            ]);
            get!("edited", "Z");
            c.extend([
                If(EMPTY),
                LocalGet(1),
                call!("java/awt/AWTEvent", "getID", "()I"),
                I32Const(1005),
                I32Ne,
                If(EMPTY),
                Return,
                End,
                LocalGet(0),
                call!(FORMATTED, "getFocusLostBehavior", "()I"),
                LocalTee(2),
                I32Const(3),
                I32Eq,
                If(EMPTY),
                Return,
                End,
                LocalGet(2),
                I32Const(2),
                I32LtS,
                If(EMPTY),
            ]);
            start(&mut c);
            c.extend([LocalGet(0), call!(FORMATTED, "commitEdit", "()V")]);
            parse_error(l, 3, &mut c)?;
            c.extend([
                LocalGet(2),
                I32Eqz,
                If(EMPTY),
                Return,
                End,
                End,
                End,
                End,
                LocalGet(0),
                LocalGet(0),
                call!(FORMATTED, "getValue", GET),
                call!(FORMATTED, "setValue", SET),
            ]);
        }
        _ => bail!("unknown field event {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
