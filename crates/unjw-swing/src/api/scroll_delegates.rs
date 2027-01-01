//! Scroll pane and Synth scroll bar callbacks exposed to applications.
use super::text_views::themes as theme;
use super::*;
use scroll::{BASIC, SYNC};
pub const METAL: &str = "javax/swing/plaf/metal/MetalScrollPaneUI";
pub const SYNTH: &str = "javax/swing/plaf/synth/SynthScrollPaneUI";
pub const SB: &str = laf::SYNTH_SCROLL_BAR;
pub const ACTION: &str = "javax/swing/plaf/basic/BasicScrollPaneUI$Actions";
pub const WHEEL: &str = "javax/swing/plaf/basic/BasicScrollPaneUI$MouseWheelHandler";
pub const PROP: &str = "javax/swing/plaf/basic/BasicScrollPaneUI$PropertyChangeHandler";
pub const VIEWPORT: &str = "javax/swing/plaf/basic/BasicScrollPaneUI$ViewportChangeHandler";
pub const HSB: &str = "javax/swing/plaf/basic/BasicScrollPaneUI$HSBChangeListener";
pub const VSB: &str = "javax/swing/plaf/basic/BasicScrollPaneUI$VSBChangeListener";
pub const INIT: &str = "(Ljavax/swing/plaf/basic/BasicScrollPaneUI;)V";
pub const WHEEL_T: &str = "Ljava/awt/event/MouseWheelListener;";
pub const MAKE_WHEEL: &str = "()Ljava/awt/event/MouseWheelListener;";
pub const PROPERTY: &str = "(Ljava/beans/PropertyChangeEvent;)V";
pub const SET: &str = "(Ljavax/swing/JComponent;)V";
pub const PAINT: &str = "(Ljava/awt/Graphics;Ljavax/swing/JComponent;)V";
pub const PART: &str =
    "(Ljavax/swing/plaf/synth/SynthContext;Ljava/awt/Graphics;Ljava/awt/Rectangle;)V";
pub const BASE: &str = "(Ljavax/swing/JComponent;II)I";
pub const BEHAVIOR: &str = "(Ljavax/swing/JComponent;)Ljava/awt/Component$BaselineResizeBehavior;";
pub const MAKE_PROP: &str = "()Ljava/beans/PropertyChangeListener;";
pub fn binding(n: &str) -> bool {
    matches!(n, ACTION | WHEEL | PROP | VIEWPORT | HSB | VSB)
}
pub fn handles(n: &str, k: &str) -> bool {
    binding(n)
        || matches!(n, METAL | SYNTH | SB) && !matches!(k, "<init>" | "getPreferredSize")
        || n == BASIC
            && matches!(
                k,
                "createUI"
                    | "installDefaults"
                    | "uninstallDefaults"
                    | "installKeyboardActions"
                    | "uninstallKeyboardActions"
                    | "paint"
                    | "createMouseWheelListener"
                    | "getMaximumSize"
                    | "getBaseline"
                    | "getBaselineResizeBehavior"
                    | "updateScrollBarDisplayPolicy"
                    | "updateColumnHeader"
                    | "updateRowHeader"
                    | "updateViewport"
            )
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    if n == ACTION {
        f.super_class = Some(action::ACTION.into());
        f.declare_field(PRIVATE, "operation", "I");
        f.declare_method(PUBLIC | NATIVE, "<init>", "(Ljava/lang/String;I)V");
        f.declare_method(
            PUBLIC | NATIVE,
            "actionPerformed",
            "(Ljava/awt/event/ActionEvent;)V",
        );
        return;
    }
    f.declare_field(FINAL | SYNTHETIC, "this$0", scroll::UI_TYPE);
    f.declare_method(
        NATIVE | if n == WHEEL { PROTECTED } else { PUBLIC },
        "<init>",
        INIT,
    );
    let (iface, k, d) = match n {
        WHEEL => (
            "java/awt/event/MouseWheelListener",
            "mouseWheelMoved",
            "(Ljava/awt/event/MouseWheelEvent;)V",
        ),
        PROP => (
            "java/beans/PropertyChangeListener",
            "propertyChange",
            PROPERTY,
        ),
        _ => (
            "javax/swing/event/ChangeListener",
            "stateChanged",
            "(Ljavax/swing/event/ChangeEvent;)V",
        ),
    };
    f.interfaces.push(iface.into());
    f.declare_method(PUBLIC | NATIVE, k, d);
}
pub(super) fn extend(f: &mut Definition, n: &str) {
    if !matches!(n, BASIC | METAL | SYNTH | SB) {
        return;
    }
    let a = PUBLIC | NATIVE;
    let p = PROTECTED | NATIVE;
    f.declare_method(a | STATIC, "createUI", laf::GET_UI);
    if n == BASIC {
        f.declare_field(PRIVATE, "mouseScrollListener", WHEEL_T);
        for k in [
            "installDefaults",
            "uninstallDefaults",
            "installKeyboardActions",
            "uninstallKeyboardActions",
        ] {
            f.declare_method(p, k, SYNC);
        }
        for k in [
            "updateScrollBarDisplayPolicy",
            "updateColumnHeader",
            "updateRowHeader",
            "updateViewport",
        ] {
            f.declare_method(p, k, PROPERTY);
        }
        f.declare_method(p, "createMouseWheelListener", MAKE_WHEEL);
        for (k, d) in [
            ("paint", PAINT),
            (
                "getMaximumSize",
                "(Ljavax/swing/JComponent;)Ljava/awt/Dimension;",
            ),
            ("getBaseline", BASE),
            ("getBaselineResizeBehavior", BEHAVIOR),
        ] {
            f.declare_method(a, k, d);
        }
    } else if n == METAL {
        for k in ["installUI", "uninstallUI"] {
            f.declare_method(a, k, SET);
        }
        for k in ["installListeners", "uninstallListeners"] {
            f.declare_method(a, k, SYNC);
        }
        f.declare_method(p, "uninstallListeners", SET);
        f.declare_method(p, "createScrollBarSwapListener", MAKE_PROP);
    } else {
        f.declare_field(PRIVATE, "style", synth::STYLE_REF);
        f.declare_method(PRIVATE | NATIVE, "updateStyle", SET);
        f.declare_method(PRIVATE | NATIVE, "getContext", panel_ui::CONTEXT);
        f.interfaces.extend([
            "javax/swing/plaf/synth/SynthUI".into(),
            "java/beans/PropertyChangeListener".into(),
        ]);
        for (k, d) in [
            (
                "getContext",
                "(Ljavax/swing/JComponent;)Ljavax/swing/plaf/synth/SynthContext;",
            ),
            ("paint", PAINT),
            ("update", PAINT),
            ("paintBorder", theme::PAINT_BOUNDARY),
            ("propertyChange", PROPERTY),
        ] {
            f.declare_method(a, k, d);
        }
        f.declare_method(p, "paint", theme::PAINT_CONTEXT);
        for k in [
            "installDefaults",
            "uninstallDefaults",
            "installListeners",
            "uninstallListeners",
        ] {
            f.declare_method(
                p,
                k,
                if n == SB {
                    "()V"
                } else if k == "uninstallListeners" {
                    SET
                } else {
                    SYNC
                },
            );
        }
        if n == SB {
            for (k, d) in [
                ("configureScrollBarColors", "()V"),
                ("createIncreaseButton", scrollbar_ui::CREATE),
                ("createDecreaseButton", scrollbar_ui::CREATE),
                ("getMinimumThumbSize", scrollbar_ui::SIZE),
                ("setThumbRollover", "(Z)V"),
                ("paintTrack", PART),
                ("paintThumb", PART),
            ] {
                f.declare_method(p, k, d);
            }
            f.declare_method(a, "getSupportsAbsolutePositioning", "()Z");
        }
    }
}
