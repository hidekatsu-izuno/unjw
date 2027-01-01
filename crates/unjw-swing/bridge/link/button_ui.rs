//! Basic button delegates are shared. Event state belongs to listeners
//! installed on the individual buttons.
use super::*;
use unjw_swing::api::{
    UTILITIES,
    button::{BUTTON_API, GROUP},
    button_ui as ui,
    component::{
        ABSTRACT_BUTTON as B, BUTTON_ARG, COMPONENT as JC, GET_MODEL, ICON_TYPE, PUSH, SWITCH,
    },
    laf::{LAF, MANAGER},
};
pub(super) mod caption;
mod keys;
mod listener;
mod paint;
const AWT: &str = "java/awt/Component";
const STR: &str = "java/lang/String";
const MODEL: &str = BUTTON_API;
const UI: &str = ui::BASIC;
const HANDLER: &str = ui::LISTENER;
const E: BlockType = BlockType::Empty;
const I: ValType = ValType::I32;
const GET: &str = "(Ljava/lang/Object;)Ljava/lang/Object;";
const SOURCE: &str = "()Ljava/lang/Object;";
const INSTALL: &str = "(Ljavax/swing/JComponent;Ljava/lang/String;Ljava/lang/Object;)V";
fn find<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    target: &str,
    t: &str,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let list = format!("[Ljava/awt/event/{t}Listener;");
    let arr = l.classes.load(&list)?;
    c.extend([
        LocalGet(1),
        Call(
            l.virtual_call(
                class,
                &method(AWT, &format!("get{t}Listeners"), &format!("(){list}")),
                false,
            )?
            .0,
        ),
        LocalSet(2),
        Block(E),
        Loop(E),
        LocalGet(3),
        LocalGet(2),
        cast(arr),
        ArrayLen,
        I32GeU,
        BrIf(1),
        LocalGet(2),
        cast(arr),
        LocalGet(3),
        ArrayGet(arr),
        LocalTee(4),
        RefTestNonNull(HeapType::Concrete(l.classes.load(target)?)),
        If(E),
        LocalGet(4),
        Return,
        End,
        LocalGet(3),
        I32Const(1),
        I32Add,
        LocalSet(3),
        Br(0),
        End,
        End,
        RefNull(NULL_REF),
    ]);
    Ok(())
}
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut locals = vec![];
    let mut c = vec![];
    if k != "createUI" {
        nonnull(0, l, &mut c);
    }
    if matches!(n, ui::KEYS | ui::ACTIONS)
        || k == "toggleKeys"
        || n == HANDLER
            && matches!(
                k,
                "installKeyboardActions" | "uninstallKeyboardActions" | "updateMnemonicBinding"
            )
    {
        return keys::bind(l, class, m, c);
    }
    if n == HANDLER {
        return listener::bind(l, class, m, c);
    }
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    macro_rules! stat {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($t, $k, $d), false)?)
        };
    }
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, n, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($k:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, n, $k, $d)?),
            ])
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! prefix {
        ($s:expr) => {
            c.extend([
                LocalGet(0),
                call!(UI, "getPropertyPrefix", ui::PREFIX),
                lit!($s),
                call!(STR, "concat", "(Ljava/lang/String;)Ljava/lang/String;"),
            ])
        };
    }
    match k {
        "createUI" => {
            let idx = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: n.into(),
                        name: "shared".into(),
                        descriptor: ui::SHARED.into(),
                    },
                    true,
                    true,
                )?
                .index;
            let ty = l.allocate(class, n)?;
            let init = l
                .construct(class, &method(n, "<init>", "()V"), ty, ty)?
                .context("button UI")?;
            locals.push(PAYLOAD);
            c.extend([
                GlobalGet(idx),
                RefIsNull,
                If(E),
                l.new_object(ty),
                LocalTee(1),
                Call(init),
                LocalGet(1),
                GlobalSet(idx),
                End,
                GlobalGet(idx),
            ]);
        }
        "getPropertyPrefix" => {
            let p = match n {
                ui::CHECK => "CheckBox.",
                ui::RADIO => "RadioButton.",
                ui::TOGGLE => "ToggleButton.",
                _ => "Button.",
            };
            c.push(lit!(p));
        }
        "getDefaultIcon" => get!("icon", ICON_TYPE),
        "getDefaultTextIconGap" => get!("defaultTextIconGap", "I"),
        "getTextShiftOffset" if n == ui::TOGGLE => c.push(I32Const(0)),
        "getTextShiftOffset" => get!("shiftOffset", "I"),
        "clearTextShiftOffset" => put!("shiftOffset", "I", I32Const(0)),
        "setTextShiftOffset" => {
            c.extend([LocalGet(0), cast(class)]);
            get!("defaultTextShiftOffset", "I");
            c.push(store(class, slot(l, class, m, n, "shiftOffset", "I")?));
        }
        "installUI" | "uninstallUI" => {
            let install = k == "installUI";
            let steps = if install {
                [
                    "installDefaults",
                    "installListeners",
                    "installKeyboardActions",
                ]
            } else {
                [
                    "uninstallKeyboardActions",
                    "uninstallListeners",
                    "uninstallDefaults",
                ]
            };
            for step in steps {
                c.extend([LocalGet(0), LocalGet(1), call!(UI, step, BUTTON_ARG)]);
            }
            caption::refresh(l, class, &mut c, 1, install)?;
        }
        "installDefaults" | "uninstallDefaults" if n == ui::RADIO => {
            c.extend([
                LocalGet(0),
                LocalGet(1),
                Call(l.special_call(class, &method(UI, k, BUTTON_ARG), false)?.0),
            ]);
            if k == "installDefaults" {
                get!("initialized", "Z");
                c.extend([I32Eqz, If(E), LocalGet(0), cast(class)]);
                prefix!("icon");
                c.extend([
                    stat!(MANAGER, "getIcon", "(Ljava/lang/Object;)Ljavax/swing/Icon;"),
                    store(class, slot(l, class, m, n, "icon", ICON_TYPE)?),
                ]);
                put!("initialized", "Z", I32Const(1));
                c.push(End);
            } else {
                put!("initialized", "Z", I32Const(0));
            }
        }
        "installDefaults" => {
            locals.push(PAYLOAD);
            c.extend([LocalGet(0), cast(class)]);
            prefix!("textShiftOffset");
            c.extend([
                stat!(MANAGER, "getInt", "(Ljava/lang/Object;)I"),
                store(class, slot(l, class, m, n, "defaultTextShiftOffset", "I")?),
                LocalGet(1),
                lit!("opaque"),
                LocalGet(1),
                call!(B, "isContentAreaFilled", "()Z"),
                stat!("java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;"),
                stat!(LAF, "installProperty", INSTALL),
                LocalGet(1),
                call!(B, "getMargin", "()Ljava/awt/Insets;"),
                LocalTee(2),
            ]);
            let resource = l.classes.load(unjw_swing::api::resources::RESOURCE)?;
            l.type_test(resource, &mut c);
            c.extend([LocalGet(2), RefIsNull, I32Or, If(E)]);
            prefix!("margin");
            c.extend([
                stat!(
                    MANAGER,
                    "getInsets",
                    "(Ljava/lang/Object;)Ljava/awt/Insets;"
                ),
                LocalTee(2),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(1),
                LocalGet(2),
                call!(B, "setMargin", "(Ljava/awt/Insets;)V"),
                End,
                End,
                LocalGet(1),
            ]);
            for name in ["background", "foreground", "font"] {
                prefix!(name);
            }
            c.extend([stat!(LAF,"installColorsAndFont","(Ljavax/swing/JComponent;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V"),LocalGet(1)]);
            prefix!("border");
            c.push(stat!(
                LAF,
                "installBorder",
                "(Ljavax/swing/JComponent;Ljava/lang/String;)V"
            ));
            prefix!("rollover");
            c.extend([
                stat!(MANAGER, "get", GET),
                LocalTee(2),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(1),
                lit!("rolloverEnabled"),
                LocalGet(2),
                stat!(LAF, "installProperty", INSTALL),
                End,
                LocalGet(1),
                lit!("iconTextGap"),
                I32Const(4),
                stat!("java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;"),
                stat!(LAF, "installProperty", INSTALL),
            ]);
        }
        "uninstallDefaults" => c.extend([LocalGet(1), stat!(LAF, "uninstallBorder", ui::UI_ARG)]),
        "createButtonListener" => {
            locals.push(PAYLOAD);
            let ty = l.allocate(class, HANDLER)?;
            let init = l
                .construct(class, &method(HANDLER, "<init>", BUTTON_ARG), ty, ty)?
                .context("button listener")?;
            c.extend([
                l.new_object(ty),
                LocalTee(2),
                LocalGet(1),
                Call(init),
                LocalGet(2),
            ]);
        }
        "getButtonListener" => {
            locals.extend([PAYLOAD, I, PAYLOAD]);
            find(l, class, HANDLER, "MouseMotion", &mut c)?;
        }
        "getToggleHandler" => {
            locals.extend([PAYLOAD, I, PAYLOAD]);
            find(l, class, ui::KEYS, "Key", &mut c)?;
        }
        "installListeners" | "uninstallListeners" => {
            let add = k == "installListeners";
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(
                    UI,
                    if add {
                        "createButtonListener"
                    } else {
                        "getButtonListener"
                    },
                    ui::BUTTON_LISTENER
                ),
                LocalTee(2),
                RefIsNull,
                I32Eqz,
                If(E),
            ]);
            for &(event, ty) in ui::EVENTS {
                let op = if add { "add" } else { "remove" };
                c.extend([
                    LocalGet(1),
                    LocalGet(2),
                    call!(
                        if event == "Change" { B } else { AWT },
                        &format!("{op}{event}Listener"),
                        &format!("(L{ty};)V")
                    ),
                ]);
            }
            c.extend([
                End,
                LocalGet(1),
                RefTestNonNull(HeapType::Concrete(l.classes.load(SWITCH)?)),
                If(E),
                LocalGet(0),
                LocalGet(1),
                I32Const(add as i32),
                call!(UI, "toggleKeys", "(Ljavax/swing/AbstractButton;Z)V"),
                End,
            ]);
        }
        "installKeyboardActions" | "uninstallKeyboardActions" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(UI, "getButtonListener", ui::BUTTON_LISTENER),
                LocalTee(2),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(2),
                LocalGet(1),
                call!(HANDLER, k, ui::UI_ARG),
                End,
            ]);
        }
        _ => return paint::bind(l, class, m, c),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
