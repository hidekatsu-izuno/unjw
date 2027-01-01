//! AccessibleJSpinner exposes one editor, two model actions and accessible
//! text delegated to the current editor rather than a cached text field.
use super::*;
use unjw_swing::api::{
    accessible::{BASE_CONTEXT, CONTEXT_GET},
    action::FIRE,
};
const CTX: &str = "javax/accessibility/AccessibleContext";
const VALUE: &str = "Ljava/lang/Object;";
const UTIL: &str = "javax/swing/SwingUtilities";

pub(crate) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let mut locals = vec![];
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(class, &method($o, $k, $d), $o == s::MODEL_API)?
                    .0,
            )
        };
    }
    macro_rules! stat {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($o, $k, $d), false)?)
        };
    }
    macro_rules! owner {
        () => {
            field(
                class,
                read_slot(l, class, m, BASE_CONTEXT, "component", s::INPUT_TYPE)?,
                0,
                &mut c,
            )
        };
    }
    macro_rules! model {
        () => {{
            owner!();
            c.push(call!(s::WIDGET, "getModel", s::READ_MODEL));
        }};
    }
    macro_rules! editor {
        () => {{
            owner!();
            c.push(call!(s::WIDGET, "getEditor", s::READ_EDITOR));
        }};
    }
    match k {
        "<init>" => {
            let base = l.classes.load(BASE_CONTEXT)?;
            let init = l
                .construct(
                    class,
                    &method(BASE_CONTEXT, "<init>", s::WRITE_EDITOR),
                    base,
                    class,
                )?
                .context("accessible spinner base")?;
            c.extend([
                LocalGet(0),
                LocalGet(1),
                Call(init),
                LocalGet(0),
                cast(class),
                LocalGet(1),
                call!(s::WIDGET, "getModel", s::READ_MODEL),
                call!(s::MODEL_API, "getValue", GET),
                store(
                    class,
                    slot(l, class, m, api::ACCESS, "oldModelValue", VALUE)?,
                ),
                LocalGet(1),
                LocalGet(0),
                call!(s::WIDGET, "addChangeListener", s::CHANGE_DESC),
            ]);
        }
        "stateChanged" => {
            nonnull(1, l, &mut c);
            locals.push(PAYLOAD);
            let old = slot(l, class, m, api::ACCESS, "oldModelValue", VALUE)?;
            model!();
            c.extend([
                call!(s::MODEL_API, "getValue", GET),
                LocalSet(2),
                LocalGet(0),
                string(l, "AccessibleValue"),
            ]);
            field(class, old, 0, &mut c);
            c.extend([
                LocalGet(2),
                call!(CTX, "firePropertyChange", FIRE),
                LocalGet(0),
                string(l, "AccessibleText"),
                RefNull(NULL_REF),
                I32Const(0),
                stat!("java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;"),
                call!(CTX, "firePropertyChange", FIRE),
                LocalGet(0),
                cast(class),
                LocalGet(2),
                store(class, old),
            ]);
        }
        "getAccessibleChildrenCount" | "getAccessibleChild" => {
            let count = k == "getAccessibleChildrenCount";
            if !count {
                c.extend([LocalGet(1), If(E), RefNull(NULL_REF), Return, End]);
            }
            editor!();
            c.extend([
                call!(AWT, "getAccessibleContext", CONTEXT_GET),
                RefIsNull,
                I32Eqz,
            ]);
            if !count {
                c.push(If(BlockType::Result(PAYLOAD)));
                editor!();
                c.extend([Else, RefNull(NULL_REF), End]);
            }
        }
        "getAccessibleText" | "getAccessibleValue" | "getAccessibleAction" => c.push(LocalGet(0)),
        "getAccessibleActionCount" => c.push(I32Const(2)),
        "getAccessibleActionDescription" => c.extend([
            LocalGet(1),
            I32Eqz,
            If(E),
            string(l, "increment"),
            Return,
            End,
            LocalGet(1),
            I32Const(1),
            I32Eq,
            If(E),
            string(l, "decrement"),
            Return,
            End,
            RefNull(NULL_REF),
        ]),
        "getCurrentAccessibleValue" | "getMinimumAccessibleValue" | "getMaximumAccessibleValue" => {
            locals.push(PAYLOAD);
            model!();
            if k == "getCurrentAccessibleValue" {
                c.push(call!(s::MODEL_API, "getValue", GET));
            } else {
                c.extend([
                    LocalTee(1),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(s::SPINNER_NUMBER)?)),
                    I32Eqz,
                    If(E),
                    RefNull(NULL_REF),
                    Return,
                    End,
                    LocalGet(1),
                    call!(
                        s::SPINNER_NUMBER,
                        if k == "getMinimumAccessibleValue" {
                            "getMinimum"
                        } else {
                            "getMaximum"
                        },
                        "()Ljava/lang/Comparable;"
                    ),
                ]);
            }
            c.extend([
                LocalTee(1),
                RefTestNonNull(HeapType::Concrete(l.classes.load("java/lang/Number")?)),
                If(BlockType::Result(PAYLOAD)),
                LocalGet(1),
                Else,
                RefNull(NULL_REF),
                End,
            ]);
        }
        "setCurrentAccessibleValue" | "doAccessibleAction" => {
            locals.push(PAYLOAD);
            if k == "doAccessibleAction" {
                c.extend([
                    LocalGet(1),
                    I32Const(1),
                    I32GtU,
                    If(E),
                    I32Const(0),
                    Return,
                    End,
                    LocalGet(1),
                    If(BlockType::Result(PAYLOAD)),
                ]);
                owner!();
                c.extend([call!(s::WIDGET, "getPreviousValue", GET), Else]);
                owner!();
                c.extend([call!(s::WIDGET, "getNextValue", GET), End, LocalSet(2)]);
            }
            try_value(&mut c);
            model!();
            c.extend([
                LocalGet(if k == "doAccessibleAction" { 2 } else { 1 }),
                call!(s::MODEL_API, "setValue", SET),
                I32Const(1),
            ]);
            on_rejection(l, 2, &mut c)?;
            c.push(I32Const(0));
        }
        _ => {
            let edit = api::WRITE.contains(&(k, d));
            let target = if edit { api::EDIT } else { api::TEXT };
            let argc = match k {
                "getCharCount" | "getCaretPosition" | "getSelectionStart" | "getSelectionEnd"
                | "getSelectedText" => 0,
                "getIndexAtPoint"
                | "getCharacterBounds"
                | "getCharacterAttribute"
                | "setTextContents"
                | "paste" => 1,
                "replaceText" | "setAttributes" => 3,
                _ => 2,
            };
            let temp = argc + 1;
            locals.push(PAYLOAD);
            let fallback = |c: &mut Vec<W<'static>>| {
                if d.ends_with('I') {
                    c.push(I32Const(-1));
                } else if !d.ends_with('V') {
                    c.push(RefNull(NULL_REF));
                }
                c.push(Return);
            };
            editor!();
            c.extend([
                LocalTee(temp),
                RefTestNonNull(HeapType::Concrete(l.classes.load(s::DEFAULT_EDITOR)?)),
                If(E),
                LocalGet(temp),
                call!(s::DEFAULT_EDITOR, "getTextField", s::GET_INPUT),
                LocalSet(temp),
                Else,
                LocalGet(temp),
            ]);
            let accessible = l.classes.load("javax/accessibility/Accessible")?;
            l.type_test(accessible, &mut c);
            c.extend([I32Eqz, If(E)]);
            fallback(&mut c);
            c.extend([End, End, LocalGet(temp), RefIsNull, If(E)]);
            fallback(&mut c);
            c.extend([
                End,
                LocalGet(temp),
                call!(AWT, "getAccessibleContext", CONTEXT_GET),
                LocalTee(temp),
                RefIsNull,
                If(E),
            ]);
            fallback(&mut c);
            c.extend([
                End,
                LocalGet(temp),
                call!(
                    CTX,
                    "getAccessibleText",
                    "()Ljavax/accessibility/AccessibleText;"
                ),
                LocalTee(temp),
            ]);
            let id = l.classes.load(target)?;
            l.type_test(id, &mut c);
            c.extend([I32Eqz, If(E)]);
            fallback(&mut c);
            c.push(End);
            if matches!(k, "getIndexAtPoint" | "getCharacterBounds") {
                let win = stat!(
                    UTIL,
                    "getWindowAncestor",
                    "(Ljava/awt/Component;)Ljava/awt/Window;"
                );
                owner!();
                c.push(win.clone());
                editor!();
                c.extend([win, RefEq, I32Eqz, If(E)]);
                fallback(&mut c);
                c.push(End);
            }
            c.push(LocalGet(temp));
            if k == "getIndexAtPoint" {
                owner!();
                c.push(LocalGet(1));
                editor!();
                c.push(stat!(
                    UTIL,
                    "convertPoint",
                    "(Ljava/awt/Component;Ljava/awt/Point;Ljava/awt/Component;)Ljava/awt/Point;"
                ));
            } else {
                for idx in 1..=argc {
                    c.push(LocalGet(idx));
                }
            }
            c.push(Call(l.virtual_call(class, &method(target, k, d), true)?.0));
            if k == "getCharacterBounds" {
                c.extend([
                    LocalTee(temp),
                    RefIsNull,
                    If(E),
                    RefNull(NULL_REF),
                    Return,
                    End,
                ]);
                editor!();
                c.push(LocalGet(temp));
                owner!();
                c.push(stat!(UTIL,"convertRectangle","(Ljava/awt/Component;Ljava/awt/Rectangle;Ljava/awt/Component;)Ljava/awt/Rectangle;"));
            }
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
