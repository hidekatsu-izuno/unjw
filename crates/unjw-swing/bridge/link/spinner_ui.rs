//! BasicSpinnerUI coordinates the editor, two arrow controls, layout and
//! keyboard actions. Component state and installed listeners stay in the guest.
use super::*;
use unjw_swing::api::{
    UTILITIES,
    button::BUTTON_API as MODEL,
    component::{ABSTRACT_BUTTON as BUTTON, COMPONENT as JC, PANEL, PUSH},
    laf::{self, LAF, MANAGER},
    resources::RESOURCE,
    spinner as s, spinner_ui as u,
};
mod action;
mod arrow;
mod date;
mod editor;
mod handler;
mod layout;
mod synth;
const AWT: &str = "java/awt/Component";
const CON: &str = "java/awt/Container";
const DIM: &str = "java/awt/Dimension";
const INS: &str = "java/awt/Insets";
const UI: &str = u::BASIC;
const SP: &str = s::WIDGET;
const E: BlockType = BlockType::Empty;
const I: ValType = ValType::I32;
const HANDLER: &str = "()Ljavax/swing/plaf/basic/BasicSpinnerUI$Handler;";
const PCL: &str = "(Ljava/beans/PropertyChangeListener;)V";
const EDITOR: &str = "(Ljavax/swing/JComponent;Z)V";
const CHILDREN: &str = "(Ljava/awt/Container;ZZ)V";
const GET: &str = "()Ljava/lang/Object;";
const READ: &str = "()Ljava/lang/String;";
const WRITE: &str = "(Ljava/lang/String;)V";
const GET_BORDER: &str = "()Ljavax/swing/border/Border;";
const SET_BORDER: &str = "(Ljavax/swing/border/Border;)V";
const CUR_UI: &str = "()Ljavax/swing/plaf/SpinnerUI;";
fn lit<R: Read + Seek>(l: &mut Linker<R>, s: &str) -> W<'static> {
    Call(l.string_literal(&s.encode_utf16().collect::<Vec<_>>()).1)
}
fn action_index<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    next: bool,
) -> Result<u32> {
    Ok(l.field(
        class,
        m,
        &FieldRef {
            class: UI.into(),
            name: if next {
                "nextButtonHandler"
            } else {
                "previousButtonHandler"
            }
            .into(),
            descriptor: u::ACTION_REF.into(),
        },
        true,
        true,
    )?
    .index)
}
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    let n = m.class.as_str();
    let k = m.name.as_str();
    if k != "createUI" {
        nonnull(0, l, &mut c);
    }
    if u::synth(n) {
        return synth::bind(l, class, m, c);
    }
    match n {
        u::HANDLER => return handler::bind(l, class, m, c),
        u::ACTION => return action::bind(l, class, m, c),
        u::ARROW => return arrow::bind(l, class, m, c),
        _ => {}
    }
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($o, $k, $d), false)?.0)
        };
    }
    macro_rules! stat {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($o, $k, $d), false)?)
        };
    }
    macro_rules! get {
        ($k:expr,$t:expr) => {
            field(class, read_slot(l, class, m, UI, $k, $t)?, 0, &mut c)
        };
    }
    macro_rules! sp {
        () => {
            get!("spinner", s::SPINNER_TYPE)
        };
    }
    macro_rules! put {
        ($k:expr,$t:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, UI, $k, $t)?),
            ])
        };
    }
    macro_rules! alloc{($o:expr,$idx:expr,$d:expr,$($v:expr),*)=>{{
let id=l.allocate(class,$o)?;
let init=l.construct(class,&method($o,"<init>",$d),id,id)?.context("spinner control")?;
c.extend([l.new_object(id),LocalTee($idx),$($v,)*Call(init)]);
}};}
    match k {
        "<init>" => {
            locals.push(PAYLOAD);
            for (next, name) in [(true, "increment"), (false, "decrement")] {
                let id = action_index(l, class, m, next)?;
                c.extend([GlobalGet(id), RefIsNull, If(E)]);
                alloc!(
                    u::ACTION,
                    1,
                    u::ARROW_INIT,
                    lit(l, name),
                    I32Const(i32::from(next))
                );
                c.extend([LocalGet(1), GlobalSet(id), End]);
            }
        }
        "createUI" => {
            locals.push(PAYLOAD);
            alloc!(UI, 1, "()V",);
            c.push(LocalGet(1));
        }
        "installUI" => {
            locals.push(PAYLOAD);
            put!("spinner", s::SPINNER_TYPE, LocalGet(1));
            for op in ["installDefaults", "installListeners"] {
                c.extend([LocalGet(0), call!(UI, op, "()V")]);
            }
            for (_, name) in u::PARTS {
                let desc = if name == "Editor" {
                    s::READ_EDITOR
                } else {
                    "()Ljava/awt/Component;"
                };
                let op = if name == "Editor" {
                    "createEditor".to_string()
                } else {
                    format!("create{name}Button")
                };
                c.extend([
                    LocalGet(0),
                    call!(UI, &op, desc),
                    LocalTee(2),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                ]);
                sp!();
                c.extend([LocalGet(2), lit(l, name), call!(CON, "add", u::ADD), End]);
            }
            for op in ["updateEnabledState", "installKeyboardActions"] {
                c.extend([LocalGet(0), call!(UI, op, "()V")]);
            }
        }
        "uninstallUI" => {
            for op in ["uninstallDefaults", "uninstallListeners"] {
                c.extend([LocalGet(0), call!(UI, op, "()V")]);
            }
            put!("spinner", s::SPINNER_TYPE, RefNull(NULL_REF));
            c.extend([LocalGet(1), call!(CON, "removeAll", "()V")]);
        }
        "installDefaults" => {
            sp!();
            c.extend([
                LocalGet(0),
                call!(UI, "createLayout", u::LAYOUT),
                call!(CON, "setLayout", "(Ljava/awt/LayoutManager;)V"),
            ]);
            sp!();
            c.extend([
                lit(l, "Spinner.border"),
                stat!(
                    LAF,
                    "installBorder",
                    "(Ljavax/swing/JComponent;Ljava/lang/String;)V"
                ),
            ]);
            sp!();
            c.extend([lit(l,"Spinner.background"),lit(l,"Spinner.foreground"),lit(l,"Spinner.font"),stat!(LAF,"installColorsAndFont","(Ljavax/swing/JComponent;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V")]);
            sp!();
            c.extend([
                lit(l, "opaque"),
                I32Const(1),
                stat!("java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;"),
                stat!(
                    LAF,
                    "installProperty",
                    "(Ljavax/swing/JComponent;Ljava/lang/String;Ljava/lang/Object;)V"
                ),
            ]);
        }
        "uninstallDefaults" => {
            sp!();
            c.push(stat!(LAF, "uninstallBorder", s::WRITE_EDITOR));
            sp!();
            c.extend([
                RefNull(NULL_REF),
                call!(CON, "setLayout", "(Ljava/awt/LayoutManager;)V"),
            ]);
        }
        "getHandler" => {
            locals.push(PAYLOAD);
            get!("handler", u::HANDLER_REF);
            c.extend([RefIsNull, If(E)]);
            alloc!(u::HANDLER, 1, "()V",);
            put!("handler", u::HANDLER_REF, LocalGet(1));
            c.push(End);
            get!("handler", u::HANDLER_REF);
        }
        "createPropertyChangeListener" | "createLayout" => {
            c.extend([LocalGet(0), call!(UI, "getHandler", HANDLER)])
        }
        "installListeners" | "uninstallListeners" => {
            let install = k == "installListeners";
            if install {
                c.extend([
                    LocalGet(0),
                    cast(class),
                    LocalGet(0),
                    call!(UI, "createPropertyChangeListener", u::PROPERTY),
                    store(
                        class,
                        slot(l, class, m, UI, "propertyChangeListener", u::LISTENER)?,
                    ),
                ]);
            }
            sp!();
            get!("propertyChangeListener", u::LISTENER);
            c.push(call!(
                AWT,
                if install {
                    "addPropertyChangeListener"
                } else {
                    "removePropertyChangeListener"
                },
                PCL
            ));
            if install {
                c.extend([
                    lit(l, "Spinner.disableOnBoundaryValues"),
                    stat!(MANAGER, "getBoolean", "(Ljava/lang/Object;)Z"),
                    If(E),
                ]);
            }
            sp!();
            c.extend([
                LocalGet(0),
                call!(UI, "getHandler", HANDLER),
                call!(
                    SP,
                    if install {
                        "addChangeListener"
                    } else {
                        "removeChangeListener"
                    },
                    s::CHANGE_DESC
                ),
            ]);
            if install {
                c.push(End);
            }
            c.push(LocalGet(0));
            sp!();
            c.extend([
                call!(SP, "getEditor", s::READ_EDITOR),
                I32Const(i32::from(install)),
                call!(UI, "editorFocus", EDITOR),
            ]);
            if !install {
                c.push(LocalGet(0));
                sp!();
                c.extend([
                    call!(SP, "getEditor", s::READ_EDITOR),
                    I32Const(0),
                    call!(UI, "updateEditor", EDITOR),
                ]);
                put!("propertyChangeListener", u::LISTENER, RefNull(NULL_REF));
                put!("handler", u::HANDLER_REF, RefNull(NULL_REF));
            }
        }
        "createNextButton" | "createPreviousButton" => {
            let next = k == "createNextButton";
            locals.extend([PAYLOAD; 3]);
            alloc!(u::ARROW, 1, "(I)V", I32Const(if next { 1 } else { 5 }));
            c.extend([
                lit(l, "Spinner.arrowButtonBorder"),
                stat!(
                    MANAGER,
                    "getBorder",
                    "(Ljava/lang/Object;)Ljavax/swing/border/Border;"
                ),
                LocalTee(2),
            ]);
            let res = l.classes.load(RESOURCE)?;
            l.type_test(res, &mut c);
            c.push(If(E));
            alloc!(
                "javax/swing/border/CompoundBorder",
                3,
                "(Ljavax/swing/border/Border;Ljavax/swing/border/Border;)V",
                LocalGet(2),
                RefNull(NULL_REF)
            );
            c.extend([
                LocalGet(3),
                LocalSet(2),
                End,
                LocalGet(1),
                LocalGet(2),
                call!(JC, "setBorder", SET_BORDER),
                LocalGet(1),
                I32Const(1),
                call!(JC, "setInheritsPopupMenu", "(Z)V"),
                LocalGet(1),
                lit(
                    l,
                    if next {
                        "Spinner.nextButton"
                    } else {
                        "Spinner.previousButton"
                    },
                ),
                call!(AWT, "setName", WRITE),
                LocalGet(0),
                LocalGet(1),
                call!(
                    UI,
                    if next {
                        "installNextButtonListeners"
                    } else {
                        "installPreviousButtonListeners"
                    },
                    u::NAME_ARG
                ),
                LocalGet(1),
            ]);
        }
        "installNextButtonListeners" | "installPreviousButtonListeners" => {
            let idx = action_index(l, class, m, k == "installNextButtonListeners")?;
            c.extend([
                LocalGet(1),
                RefTestNonNull(HeapType::Concrete(l.classes.load(PUSH)?)),
                If(E),
                LocalGet(1),
                GlobalGet(idx),
                call!(
                    BUTTON,
                    "addActionListener",
                    "(Ljava/awt/event/ActionListener;)V"
                ),
                End,
                LocalGet(1),
                GlobalGet(idx),
                call!(AWT, "addMouseListener", "(Ljava/awt/event/MouseListener;)V"),
            ]);
        }
        "installKeyboardActions" => {
            use unjw_swing::api::{
                action::STROKE,
                maps::{ACTION_MAP, INPUT, UI_METHODS},
            };
            locals.extend([PAYLOAD; 2]);
            c.extend([
                lit(l, "Spinner.ancestorInputMap"),
                stat!(MANAGER, "get", "(Ljava/lang/Object;)Ljava/lang/Object;"),
                LocalTee(1),
                RefIsNull,
                If(E),
            ]);
            alloc!("javax/swing/plaf/InputMapUIResource", 1, "()V",);
            for (key, verb) in [
                ("UP", "increment"),
                ("KP_UP", "increment"),
                ("DOWN", "decrement"),
                ("KP_DOWN", "decrement"),
            ] {
                c.extend([
                    LocalGet(1),
                    lit(l, key),
                    stat!(
                        STROKE,
                        "getKeyStroke",
                        "(Ljava/lang/String;)Ljavax/swing/KeyStroke;"
                    ),
                    lit(l, verb),
                    call!(INPUT, "put", "(Ljavax/swing/KeyStroke;Ljava/lang/Object;)V"),
                ]);
            }
            c.push(End);
            sp!();
            c.extend([
                I32Const(1),
                LocalGet(1),
                stat!(UTILITIES, UI_METHODS[2].0, UI_METHODS[2].1),
            ]);
            alloc!("javax/swing/plaf/ActionMapUIResource", 2, "()V",);
            for (next, key) in [(true, "increment"), (false, "decrement")] {
                c.extend([
                    LocalGet(2),
                    lit(l, key),
                    GlobalGet(action_index(l, class, m, next)?),
                    call!(
                        ACTION_MAP,
                        "put",
                        "(Ljava/lang/Object;Ljavax/swing/Action;)V"
                    ),
                ]);
            }
            sp!();
            c.extend([
                LocalGet(2),
                stat!(UTILITIES, UI_METHODS[3].0, UI_METHODS[3].1),
            ]);
        }
        "getBaseline" | "getBaselineResizeBehavior" => return layout::baseline(l, class, m, c),
        _ => return editor::bind(l, class, m, c),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
