//! AccessibleText queries on application documents. UTF-16 indexing and
//! password masking use the same Rust implementation as direct clients.
use super::*;
use unjw_swing::api::{
    accessible::{ACCESS_AREA, ACCESS_TEXT, BASE_CONTEXT},
    laf,
    text::{DOC, GET_DOC, INSERT_TEXT, PASSWORD, TEXT_COMPONENT},
};
mod bounds;
mod events;
mod extra;
pub(super) use events::notify;
const EMPTY: BlockType = BlockType::Empty;
const STATE: &str = "javax/accessibility/AccessibleState";
const SEQUENCE: &str = "javax/accessibility/AccessibleTextSequence";
const STRING: &str = "java/lang/String";
const READ: &str = "()Ljava/lang/String;";
const WRITE: &str = "(Ljava/lang/String;)V";
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let key = m.name.as_str();
    let desc = m.descriptor.as_str();
    let owner = m.class.as_str();
    let next = l.signature(desc)?.params.len() as u32 + 1;
    let mut locals = vec![PAYLOAD];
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
    c.push(LocalSet(next));
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), $t == DOC)?.0)
        };
    }
    macro_rules! document {
        () => {
            c.extend([
                LocalGet(next),
                call!(TEXT_COMPONENT, "getDocument", GET_DOC),
            ])
        };
    }
    if unjw_swing::api::accessible::text_ops::EXTRA.contains(&(key, desc))
        || matches!(
            key,
            "trackDocument" | "snapshot" | "flushRemoval" | "textChanged"
        )
    {
        return extra::bind(l, class, m, c, next);
    }
    match key {
        "getAccessibleStateSet" => {
            let parent = if owner == ACCESS_TEXT {
                BASE_CONTEXT
            } else {
                ACCESS_TEXT
            };
            let state = match owner {
                ACCESS_TEXT => "EDITABLE",
                ACCESS_AREA => "MULTI_LINE",
                _ => "SINGLE_LINE",
            };
            let id = l.classes.load(STATE)?;
            let index = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: STATE.into(),
                        name: state.into(),
                        descriptor: format!("L{STATE};"),
                    },
                    true,
                    false,
                )?
                .index;
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                Call(l.special_call(class, &method(parent, key, desc), false)?.0),
                LocalSet(2),
            ]);
            if owner == ACCESS_TEXT {
                c.extend([
                    LocalGet(1),
                    call!(TEXT_COMPONENT, "isEditable", "()Z"),
                    If(EMPTY),
                ]);
            }
            c.extend([
                LocalGet(2),
                Call(l.initialize(id)),
                GlobalGet(index),
                call!(
                    "javax/accessibility/AccessibleStateSet",
                    "add",
                    "(Ljavax/accessibility/AccessibleState;)Z"
                ),
                Drop,
            ]);
            if owner == ACCESS_TEXT {
                c.push(End);
            }
            c.push(LocalGet(2));
        }
        "getAccessibleText" | "getAccessibleEditableText" => c.push(LocalGet(0)),
        "getCharCount" => {
            document!();
            c.push(call!(DOC, "getLength", "()I"));
        }
        "getCaretPosition" | "getSelectionStart" | "getSelectionEnd" => {
            c.extend([LocalGet(next), call!(TEXT_COMPONENT, key, desc)])
        }
        "getSelectedText" => {
            c.extend([
                LocalGet(0),
                LocalGet(next),
                call!(TEXT_COMPONENT, "getSelectionStart", "()I"),
                LocalGet(next),
                call!(TEXT_COMPONENT, "getSelectionEnd", "()I"),
                call!(ACCESS_TEXT, "getTextRange", "(II)Ljava/lang/String;"),
            ]);
        }
        "setTextContents" => c.extend([
            LocalGet(next),
            LocalGet(1),
            call!(TEXT_COMPONENT, "setText", WRITE),
        ]),
        "selectText" | "replaceText" => {
            c.extend([
                LocalGet(next),
                LocalGet(1),
                LocalGet(2),
                call!(TEXT_COMPONENT, "select", "(II)V"),
            ]);
            if key == "replaceText" {
                c.extend([
                    LocalGet(next),
                    LocalGet(3),
                    call!(TEXT_COMPONENT, "replaceSelection", WRITE),
                ]);
            }
        }
        "insertTextAtIndex" => {
            c.extend([LocalGet(2), RefIsNull, If(EMPTY), Return, End, LocalGet(1)]);
            document!();
            c.extend([
                call!(DOC, "getLength", "()I"),
                I32GtU,
                If(EMPTY),
                Return,
                End,
            ]);
            document!();
            c.extend([
                LocalGet(1),
                LocalGet(2),
                RefNull(NULL_REF),
                call!(DOC, "insertString", INSERT_TEXT),
            ]);
        }
        "delete" => {
            locals.push(ValType::I32);
            c.extend([
                LocalGet(next),
                call!(TEXT_COMPONENT, "isEditable", "()Z"),
                LocalGet(next),
                call!("java/awt/Component", "isEnabled", "()Z"),
                I32And,
                If(EMPTY),
                LocalGet(1),
                LocalGet(2),
                I32GtS,
                If(EMPTY),
                LocalGet(1),
                LocalSet(4),
                LocalGet(2),
                LocalSet(1),
                LocalGet(4),
                LocalSet(2),
                End,
                LocalGet(1),
                I32Const(0),
                I32GeS,
                LocalGet(2),
            ]);
            document!();
            c.extend([call!(DOC, "getLength", "()I"), I32LeS, I32And, If(EMPTY)]);
            document!();
            c.extend([
                LocalGet(1),
                LocalGet(2),
                LocalGet(1),
                I32Sub,
                call!(DOC, "remove", "(II)V"),
                End,
                Else,
                Call(l.call(
                    class,
                    &method(laf::MANAGER, "getLookAndFeel", laf::GET_LAF),
                    false,
                )?),
                LocalGet(next),
                call!(laf::LAF, "provideErrorFeedback", "(Ljava/awt/Component;)V"),
                End,
            ]);
        }
        _ => {
            let sequence = key.starts_with("getTextSequence");
            let range = key == "getTextRange";
            let direction = if key.contains("Before") {
                -1
            } else {
                i32::from(key.contains("After"))
            };
            let chars = l.classes.load("[C")?;
            locals.extend([PAYLOAD, ValType::I32, ValType::I32, ValType::I32, PAYLOAD]);
            c.extend([
                LocalGet(next),
                call!(TEXT_COMPONENT, "getText", READ),
                call!(STRING, "toCharArray", "()[C"),
                LocalTee(4),
                cast(chars),
                I32Const(i32::from(range)),
                if range { I32Const(0) } else { LocalGet(1) },
                if range { LocalGet(1) } else { LocalGet(2) },
                if range {
                    LocalGet(2)
                } else {
                    I32Const(direction)
                },
                LocalGet(next),
                RefTestNonNull(HeapType::Concrete(l.classes.load(PASSWORD)?)),
                If(BlockType::Result(ValType::I32)),
                LocalGet(next),
                call!(PASSWORD, "getEchoChar", "()C"),
                Else,
                I32Const(-1),
                End,
                Call(l.import(Import::SwingAccessibleTextRange)),
                LocalSet(7),
                LocalSet(6),
                LocalSet(5),
                LocalGet(5),
                I32Const(-2),
                I32Eq,
                If(EMPTY),
            ]);
            throw(Builtin::IllegalArgumentException, l, &mut c);
            c.extend([
                End,
                LocalGet(5),
                I32Const(0),
                I32LtS,
                If(EMPTY),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(4),
                LocalGet(5),
                LocalGet(7),
                Call(l.call(
                    class,
                    &method(STRING, "valueOf", "([CII)Ljava/lang/String;"),
                    false,
                )?),
            ]);
            if sequence {
                let ty = l.allocate(class, SEQUENCE)?;
                let init = l
                    .construct(
                        class,
                        &method(SEQUENCE, "<init>", "(IILjava/lang/String;)V"),
                        ty,
                        ty,
                    )?
                    .context("accessible text sequence")?;
                c.extend([
                    LocalSet(4),
                    l.new_object(ty),
                    LocalTee(8),
                    LocalGet(5),
                    LocalGet(6),
                    LocalGet(4),
                    Call(init),
                    LocalGet(8),
                ]);
            }
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
