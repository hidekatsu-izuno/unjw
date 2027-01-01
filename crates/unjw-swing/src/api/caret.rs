use super::spinner::{CHANGE_DESC, CHANGE_EVENT, GET_LISTENERS, REG_TYPE};
use super::*;
pub mod visual;

pub const API: &str = "javax/swing/text/Caret";
pub const DEFAULT: &str = "javax/swing/text/DefaultCaret";
pub const BASIC: &str = "javax/swing/plaf/basic/BasicTextUI$BasicCaret";
pub const NAV: &str = "javax/swing/text/NavigationFilter";
pub const BYPASS: &str = "javax/swing/text/NavigationFilter$FilterBypass";
pub const FB: &str = "javax/swing/text/DefaultCaret$DefaultFilterBypass";
pub const HANDLER: &str = "javax/swing/text/DefaultCaret$Handler";
pub const MUTABLE: &str = "javax/swing/text/JTextComponent$MutableCaretEvent";
pub const NOTIFY: &str = "javax/swing/event/CaretListener";
pub const NOTIFY_ARRAY: &str = "[Ljavax/swing/event/CaretListener;";
pub const BIAS_TYPE: &str = "Ljavax/swing/text/Position$Bias;";
pub const STEP: &str = "(ILjavax/swing/text/Position$Bias;)V";
pub const FILTER_STEP: &str =
    "(Ljavax/swing/text/NavigationFilter$FilterBypass;ILjavax/swing/text/Position$Bias;)V";
pub const NEXT_VISUAL: &str = "(Ljavax/swing/text/JTextComponent;ILjavax/swing/text/Position$Bias;I[Ljavax/swing/text/Position$Bias;)I";
pub const CT: &str = "Ljavax/swing/text/Caret;";
pub const DEF: &str = "Ljavax/swing/text/DefaultCaret;";
pub const INIT_OWNER: &str = "(Ljavax/swing/text/DefaultCaret;)V";
pub const GET: &str = "()Ljavax/swing/text/Caret;";
pub const SET: &str = "(Ljavax/swing/text/Caret;)V";
pub const EDITOR: &str = "Ljavax/swing/text/JTextComponent;";
pub const INSTALL: &str = "(Ljavax/swing/text/JTextComponent;)V";
pub const GET_NAV: &str = "()Ljavax/swing/text/NavigationFilter;";
pub const NAV_TYPE: &str = "Ljavax/swing/text/NavigationFilter;";
pub const FB_TYPE: &str = "Ljavax/swing/text/NavigationFilter$FilterBypass;";
pub const RELAY: &str = "Ljavax/swing/text/JTextComponent$MutableCaretEvent;";
pub const DOC_HANDLER: &str = "Ljavax/swing/text/DefaultCaret$Handler;";
pub const FIRE: &str = "(Ljavax/swing/event/CaretEvent;)V";
pub const POINT: &str = "Ljava/awt/Point;";
pub const DOC_CHANGE: &str = "(Ljavax/swing/text/Document;Ljavax/swing/text/Document;)V";
const COMPONENT: &[(&str, &str)] = &[
    ("getCaret", GET),
    ("getCaretColor", "()Ljava/awt/Color;"),
    ("setCaretColor", "(Ljava/awt/Color;)V"),
    ("setCaret", SET),
    ("getNavigationFilter", GET_NAV),
    (
        "setNavigationFilter",
        "(Ljavax/swing/text/NavigationFilter;)V",
    ),
    ("getCaretListeners", "()[Ljavax/swing/event/CaretListener;"),
    ("addCaretListener", "(Ljavax/swing/event/CaretListener;)V"),
    (
        "removeCaretListener",
        "(Ljavax/swing/event/CaretListener;)V",
    ),
];
pub fn component_method(key: &str) -> bool {
    matches!(
        key,
        "initCaret" | "fireCaretUpdate" | "caretDocumentChanged"
    ) || COMPONENT.iter().any(|(k, _)| *k == key)
}
pub(super) fn component(f: &mut Definition) {
    for &(k, d) in COMPONENT {
        f.declare_method(PUBLIC | NATIVE, k, d);
    }
    for (k, d) in [
        ("caret", CT),
        ("caretColor", "Ljava/awt/Color;"),
        ("navigationFilter", NAV_TYPE),
        ("caretEvent", RELAY),
    ] {
        f.declare_field(PRIVATE, k, d);
    }
    f.declare_method(FINAL | NATIVE, "initCaret", "()V");
    f.declare_method(FINAL | NATIVE, "caretDocumentChanged", DOC_CHANGE);
    f.declare_method(PROTECTED | NATIVE, "fireCaretUpdate", FIRE);
}
pub fn binding(name: &str) -> bool {
    matches!(
        name,
        API | DEFAULT | BASIC | NAV | BYPASS | FB | MUTABLE | HANDLER
    )
}
pub(super) fn declare(f: &mut Definition, name: &str) {
    let a = PUBLIC | NATIVE;
    let p = PROTECTED | NATIVE;
    match name {
        API | DEFAULT => {
            let flags = if name == API {
                f.access |= INTERFACE | ABSTRACT;
                PUBLIC | ABSTRACT
            } else {
                a
            };
            for (k, d) in [
                ("install", INSTALL),
                ("deinstall", INSTALL),
                ("paint", "(Ljava/awt/Graphics;)V"),
                ("addChangeListener", CHANGE_DESC),
                ("removeChangeListener", CHANGE_DESC),
                ("isVisible", "()Z"),
                ("setVisible", "(Z)V"),
                ("isSelectionVisible", "()Z"),
                ("setSelectionVisible", "(Z)V"),
                ("getMagicCaretPosition", "()Ljava/awt/Point;"),
                ("setMagicCaretPosition", "(Ljava/awt/Point;)V"),
                ("getBlinkRate", "()I"),
                ("setBlinkRate", "(I)V"),
                ("getDot", "()I"),
                ("getMark", "()I"),
                ("setDot", "(I)V"),
                ("moveDot", "(I)V"),
            ] {
                f.declare_method(flags, k, d);
            }
            if name == API {
                return;
            }
            visual::declare(f);
            f.super_class = Some("java/awt/Rectangle".into());
            for ty in [
                API,
                "java/awt/event/FocusListener",
                "java/awt/event/MouseListener",
                "java/awt/event/MouseMotionListener",
            ] {
                f.interfaces.push(ty.into());
            }
            for (i, k) in ["UPDATE_WHEN_ON_EDT", "NEVER_UPDATE", "ALWAYS_UPDATE"]
                .iter()
                .enumerate()
            {
                let n = f.literal(Literal::Integer(i as i32));
                f.declare_field(PUBLIC | STATIC | FINAL, k, "I");
                f.fields.last_mut().unwrap().constant = Some(n);
            }
            for (k, d) in [
                ("component", EDITOR),
                ("filterBypass", FB_TYPE),
                ("handler", DOC_HANDLER),
                ("dot", "I"),
                ("mark", "I"),
                ("dotBias", BIAS_TYPE),
                ("markBias", BIAS_TYPE),
                ("magicCaretPosition", POINT),
                ("updatePolicy", "I"),
                ("active", "Z"),
                ("visible", "Z"),
                ("selectionVisible", "Z"),
                ("blinkRate", "I"),
            ] {
                f.declare_field(0, k, d);
            }
            f.declare_field(PROTECTED, "listenerList", REG_TYPE);
            f.declare_field(
                PROTECTED | TRANSIENT,
                "changeEvent",
                "Ljavax/swing/event/ChangeEvent;",
            );
            for (k, d) in [
                ("<init>", "()V"),
                ("equals", "(Ljava/lang/Object;)Z"),
                ("toString", "()Ljava/lang/String;"),
                ("getUpdatePolicy", "()I"),
                ("setUpdatePolicy", "(I)V"),
                ("getDotBias", "()Ljavax/swing/text/Position$Bias;"),
                ("getMarkBias", "()Ljavax/swing/text/Position$Bias;"),
                ("isActive", "()Z"),
                ("getListeners", GET_LISTENERS),
                (
                    "getChangeListeners",
                    "()[Ljavax/swing/event/ChangeListener;",
                ),
                ("setDot", STEP),
                ("moveDot", STEP),
            ] {
                f.declare_method(a, k, d);
            }
            for k in ["focusGained", "focusLost"] {
                f.declare_method(a, k, "(Ljava/awt/event/FocusEvent;)V");
            }
            for k in [
                "mouseClicked",
                "mousePressed",
                "mouseReleased",
                "mouseEntered",
                "mouseExited",
                "mouseDragged",
                "mouseMoved",
            ] {
                f.declare_method(a, k, "(Ljava/awt/event/MouseEvent;)V");
            }
            f.declare_method(
                p | FINAL,
                "getComponent",
                "()Ljavax/swing/text/JTextComponent;",
            );
            f.declare_method(p, "fireStateChanged", "()V");
            for k in ["handleSetDot", "handleMoveDot"] {
                f.declare_method(NATIVE, k, STEP);
            }
            f.declare_method(NATIVE, "documentChanged", DOC_CHANGE);
        }
        BASIC => {
            f.super_class = Some(DEFAULT.into());
            f.interfaces.push("javax/swing/plaf/UIResource".into());
            f.declare_method(a, "<init>", "()V");
        }
        NAV => {
            f.declare_method(a, "<init>", "()V");
            f.declare_method(a, "getNextVisualPositionFrom", NEXT_VISUAL);
            for k in ["setDot", "moveDot"] {
                f.declare_method(a, k, FILTER_STEP);
            }
        }
        BYPASS | FB | HANDLER => {
            if name == BYPASS {
                f.access |= ABSTRACT;
                f.declare_method(p, "<init>", "()V");
            } else {
                f.access &= !PUBLIC;
                f.declare_method(NATIVE, "<init>", INIT_OWNER);
                f.declare_field(PRIVATE, "owner", DEF);
            }
            if name == HANDLER {
                f.interfaces.push(text::DOC_LISTENER.into());
                for k in ["insertUpdate", "removeUpdate", "changedUpdate"] {
                    f.declare_method(a, k, text::CALLBACK);
                }
            } else {
                let flags = if name == FB {
                    f.super_class = Some(BYPASS.into());
                    a
                } else {
                    PUBLIC | ABSTRACT
                };
                for (k, d) in [("getCaret", GET), ("setDot", STEP), ("moveDot", STEP)] {
                    f.declare_method(flags, k, d);
                }
            }
        }
        MUTABLE => {
            f.access &= !PUBLIC;
            f.super_class = Some(events::CARET.into());
            f.interfaces.push(LISTENER.into());
            f.declare_method(NATIVE, "<init>", INSTALL);
            f.declare_method(a, "stateChanged", CHANGE_EVENT);
            for (k, d) in [("dot", "getDot"), ("mark", "getMark")] {
                f.declare_field(PRIVATE, k, "I");
                f.declare_method(a, d, "()I");
            }
        }
        _ => unreachable!(),
    }
}
