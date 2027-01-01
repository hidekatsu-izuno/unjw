//! Extension hooks and compatibility listeners for BasicComboPopup.
use super::*;
pub const MOUSE: &str = "javax/swing/plaf/basic/BasicComboPopup$InvocationMouseHandler";
pub const MOTION: &str = "javax/swing/plaf/basic/BasicComboPopup$InvocationMouseMotionHandler";
pub const KEY_HANDLER: &str = "javax/swing/plaf/basic/BasicComboPopup$InvocationKeyHandler";
pub const ITEM: &str = "javax/swing/plaf/basic/BasicComboPopup$ItemHandler";
pub const DATA: &str = "javax/swing/plaf/basic/BasicComboPopup$ListDataHandler";
pub const LIST_MOUSE: &str = "javax/swing/plaf/basic/BasicComboPopup$ListMouseHandler";
pub const LIST_MOTION: &str = "javax/swing/plaf/basic/BasicComboPopup$ListMouseMotionHandler";
pub const SELECT: &str = "javax/swing/plaf/basic/BasicComboPopup$ListSelectionHandler";
pub const PROPERTY: &str = "javax/swing/plaf/basic/BasicComboPopup$PropertyChangeHandler";
pub const SCROLL: &str = "javax/swing/plaf/basic/BasicComboPopup$AutoScrollActionHandler";
pub const SCROLL_INIT: &str = "(Ljavax/swing/plaf/basic/BasicComboPopup;I)V";
pub const SET_MODEL: &str = "(Ljavax/swing/ComboBoxModel;)V";
pub const MOUSE_ARG: &str = "(Ljava/awt/event/MouseEvent;)V";
pub const EVENT: &str = "(Ljava/awt/event/MouseEvent;)Ljava/awt/event/MouseEvent;";
pub const BOUNDS: &str = "(IIII)Ljava/awt/Rectangle;";
pub const LISTENERS: [(&str, &str, &str); 6] = [
    (
        "listMouseListener",
        "MouseListener",
        "Ljava/awt/event/MouseListener;",
    ),
    (
        "listMouseMotionListener",
        "MouseMotionListener",
        "Ljava/awt/event/MouseMotionListener;",
    ),
    (
        "listSelectionListener",
        "ListSelectionListener",
        "Ljavax/swing/event/ListSelectionListener;",
    ),
    (
        "itemListener",
        "ItemListener",
        "Ljava/awt/event/ItemListener;",
    ),
    (
        "propertyChangeListener",
        "PropertyChangeListener",
        "Ljava/beans/PropertyChangeListener;",
    ),
    (
        "listDataListener",
        "ListDataListener",
        "Ljavax/swing/event/ListDataListener;",
    ),
];
const METHODS: &[(&str, &str)] = &[
    ("autoScrollDown", "()V"),
    ("autoScrollUp", "()V"),
    ("computePopupBounds", BOUNDS),
    ("convertMouseEvent", EVENT),
    ("delegateFocus", MOUSE_ARG),
    ("firePopupMenuCanceled", "()V"),
    ("firePopupMenuWillBecomeInvisible", "()V"),
    ("firePopupMenuWillBecomeVisible", "()V"),
    ("getPopupHeightForRowCount", "(I)I"),
    ("installComboBoxListeners", "()V"),
    ("installComboBoxModelListeners", SET_MODEL),
    ("installKeyboardActions", "()V"),
    ("installListListeners", "()V"),
    ("startAutoScrolling", "(I)V"),
    ("stopAutoScrolling", "()V"),
    ("togglePopup", "()V"),
    ("uninstallComboBoxModelListeners", SET_MODEL),
    ("uninstallKeyboardActions", "()V"),
    (
        "updateListBoxSelectionForEvent",
        "(Ljava/awt/event/MouseEvent;Z)V",
    ),
];
pub fn binding(n: &str) -> bool {
    matches!(
        n,
        MOUSE
            | MOTION
            | KEY_HANDLER
            | ITEM
            | DATA
            | LIST_MOUSE
            | LIST_MOTION
            | SELECT
            | PROPERTY
            | SCROLL
    )
}
pub fn handles(n: &str, k: &str) -> bool {
    binding(n)
        || n == POPUP
            && (METHODS.iter().any(|i| i.0 == k)
                || matches!(
                    k,
                    "getHandler"
                        | "getAccessibleContext"
                        | "uninstallingUI"
                        | "uninstallListListeners"
                )
                || k.starts_with("create")
                    && k.ends_with("Listener")
                    && !matches!(
                        k,
                        "createMouseListener" | "createMouseMotionListener" | "createKeyListener"
                    ))
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    let p = PROTECTED | NATIVE;
    if n == POPUP {
        for (k, v) in [("SCROLL_UP", 0), ("SCROLL_DOWN", 1)] {
            let i = f.literal(Literal::Integer(v));
            f.declare_field(PROTECTED | STATIC | FINAL, k, "I");
            f.fields.last_mut().unwrap().constant = Some(i);
        }
        for (k, t) in [
            ("autoscrollTimer", "Ljavax/swing/Timer;"),
            ("hasEntered", "Z"),
            ("isAutoScrolling", "Z"),
            ("scrollDirection", "I"),
            ("valueIsAdjusting", "Z"),
        ] {
            f.declare_field(PROTECTED, k, t);
        }
        for (k, _, t) in LISTENERS {
            f.declare_field(PROTECTED, k, t);
            f.declare_method(
                p,
                &format!("create{}{}", k[0..1].to_uppercase(), &k[1..]),
                &format!("(){t}"),
            );
        }
        for &(k, d) in METHODS {
            f.declare_method(p, k, d);
        }
        f.declare_method(
            NATIVE,
            "getHandler",
            "()Ljavax/swing/plaf/basic/BasicComboPopup$Handler;",
        );
        f.declare_method(NATIVE, "uninstallListListeners", "()V");
        f.declare_method(
            a,
            "getAccessibleContext",
            "()Ljavax/accessibility/AccessibleContext;",
        );
        return;
    }
    f.declare_field(FINAL | SYNTHETIC, "this$0", POPUP_OWNER);
    f.declare_method(
        if matches!(n, KEY_HANDLER | DATA) {
            a
        } else {
            p
        },
        "<init>",
        if n == SCROLL {
            SCROLL_INIT
        } else {
            HANDLER_CTOR
        },
    );
    match n {
        SCROLL => {
            f.declare_field(PRIVATE, "direction", "I");
            f.interfaces.push(timer::LISTENER.into());
            f.declare_method(a, "actionPerformed", button::ACTION_DESC);
        }
        MOUSE | LIST_MOUSE => {
            f.super_class = Some("java/awt/event/MouseAdapter".into());
            f.declare_method(a, "mousePressed", MOUSE_ARG);
            f.declare_method(a, "mouseReleased", MOUSE_ARG);
        }
        MOTION | LIST_MOTION => {
            f.super_class = Some("java/awt/event/MouseMotionAdapter".into());
            f.declare_method(
                a,
                if n == MOTION {
                    "mouseDragged"
                } else {
                    "mouseMoved"
                },
                MOUSE_ARG,
            );
        }
        KEY_HANDLER => {
            f.super_class = Some("java/awt/event/KeyAdapter".into());
            f.declare_method(a, "keyReleased", "(Ljava/awt/event/KeyEvent;)V");
        }
        ITEM => {
            f.interfaces.push("java/awt/event/ItemListener".into());
            f.declare_method(a, "itemStateChanged", "(Ljava/awt/event/ItemEvent;)V");
        }
        PROPERTY => {
            f.interfaces
                .push("java/beans/PropertyChangeListener".into());
            f.declare_method(a, "propertyChange", "(Ljava/beans/PropertyChangeEvent;)V");
        }
        SELECT => {
            f.interfaces
                .push("javax/swing/event/ListSelectionListener".into());
            f.declare_method(
                a,
                "valueChanged",
                "(Ljavax/swing/event/ListSelectionEvent;)V",
            );
        }
        DATA => {
            f.interfaces.push(list::DATA_LISTENER.into());
            for k in list::CALLBACKS {
                f.declare_method(a, k, "(Ljavax/swing/event/ListDataEvent;)V");
            }
        }
        _ => unreachable!(),
    }
}
