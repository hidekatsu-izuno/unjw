//! Basic root pane, Synth root pane and toolbar delegates.
use super::{button_ui as b, text_views::themes as t, toolbar::SYNTH as TOOL, *};
pub const BASIC: &str = "javax/swing/plaf/basic/BasicRootPaneUI";
pub const METAL: &str = "javax/swing/plaf/metal/MetalRootPaneUI";
pub const ROOT: &str = "javax/swing/plaf/synth/SynthRootPaneUI";
pub const ACTION: &str = "javax/swing/plaf/basic/BasicRootPaneUI$Actions";
pub const LAYOUT: &str = "javax/swing/plaf/synth/SynthToolBarUI$SynthToolBarLayoutManager";
pub const LISTENER: &str = "javax/swing/plaf/synth/SynthToolBarUI$1";
pub const OWNER: &str = "Ljavax/swing/plaf/synth/SynthToolBarUI;";
pub const INIT: &str = "(Ljavax/swing/plaf/synth/SynthToolBarUI;)V";
pub const ROOT_ARG: &str = "(Ljavax/swing/JRootPane;)V";
pub const CONTENT: &str =
    "(Ljavax/swing/plaf/synth/SynthContext;Ljava/awt/Graphics;Ljava/awt/Rectangle;)V";
pub const RECT: &str = "Ljava/awt/Rectangle;";
pub const LAYOUT_SIZE: &str = "(Ljava/awt/Container;)Ljava/awt/Dimension;";
pub const ACTION_INIT: &str = "(Ljava/lang/String;I)V";
pub const CREATE_LAYOUT: &str = "()Ljava/awt/LayoutManager;";
pub const TOOLS: &str = "()Ljava/awt/event/ContainerListener;";
pub const REGIONS: [(&str, &str, &str); 2] = [
    ("contentStyle", "TOOL_BAR_CONTENT", "contentContext"),
    ("dragWindowStyle", "TOOL_BAR_DRAG_WINDOW", "dragContext"),
];
pub fn binding(n: &str) -> bool {
    matches!(n, ACTION | LAYOUT | LISTENER)
}
pub fn handles(n: &str, k: &str) -> bool {
    binding(n) || matches!(n, BASIC | METAL | ROOT | TOOL) && k != "<init>"
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    if n == ACTION {
        f.super_class = Some(action::ACTION.into());
        f.declare_field(PRIVATE, "op", "I");
        f.declare_method(NATIVE, "<init>", ACTION_INIT);
        f.declare_method(a, "actionPerformed", button::ACTION_DESC);
        return;
    }
    f.declare_method(NATIVE, "<init>", INIT);
    if n == LISTENER {
        f.super_class = Some(metal_toolbar::CONTAINER.into());
        for k in ["componentAdded", "componentRemoved"] {
            f.declare_method(a, k, menu_ui::CONTAINER_ARG);
        }
    } else {
        f.declare_field(FINAL, "owner", OWNER);
        f.interfaces.push("java/awt/LayoutManager".into());
        f.declare_method(
            a,
            "addLayoutComponent",
            "(Ljava/lang/String;Ljava/awt/Component;)V",
        );
        f.declare_method(a, "removeLayoutComponent", metal_toolbar::COMP);
        f.declare_method(a, "layoutContainer", "(Ljava/awt/Container;)V");
        for k in ["minimumLayoutSize", "preferredLayoutSize"] {
            f.declare_method(a, k, LAYOUT_SIZE);
        }
    }
}
pub(super) fn extend(f: &mut Definition, n: &str) {
    if !matches!(n, BASIC | METAL | ROOT | TOOL) {
        return;
    }
    let a = PUBLIC | NATIVE;
    let p = PROTECTED | NATIVE;
    if n == METAL {
        f.declare_method(a | STATIC, "createUI", laf::GET_UI);
        f.declare_method(a, "propertyChange", menu::FIRE_PROP);
        for k in ["installUI", "uninstallUI"] {
            f.declare_method(a, k, b::UI_ARG);
        }
        f.declare_method(NATIVE, "refreshDecorations", ROOT_ARG);
        return;
    }
    if n != ROOT {
        f.interfaces
            .push("java/beans/PropertyChangeListener".into());
    }
    f.declare_method(a | STATIC, "createUI", laf::GET_UI);
    f.declare_method(a, "propertyChange", menu::FIRE_PROP);
    let arg = if n == TOOL { "()V" } else { ROOT_ARG };
    for k in ["installDefaults", "uninstallDefaults"] {
        f.declare_method(p, k, arg);
    }
    if n != ROOT {
        for k in [
            "installComponents",
            "uninstallComponents",
            "installListeners",
            "uninstallListeners",
        ] {
            f.declare_method(p, k, arg);
        }
    }
    if n == BASIC {
        f.declare_field(
            PRIVATE | STATIC,
            "rootPaneUI",
            "Ljavax/swing/plaf/RootPaneUI;",
        );
        for k in ["installUI", "uninstallUI"] {
            f.declare_method(a, k, b::UI_ARG);
        }
        for k in ["installKeyboardActions", "uninstallKeyboardActions"] {
            f.declare_method(p, k, ROOT_ARG);
        }
        f.declare_method(NATIVE, "updateDefaultButtonBindings", ROOT_ARG);
        return;
    }
    f.interfaces.push(t::SYNTH_UI.into());
    f.declare_field(PRIVATE, "style", synth::STYLE_REF);
    for k in ["updateStyle", "refreshStyle"] {
        f.declare_method(PRIVATE | NATIVE, k, b::UI_ARG);
    }
    f.declare_method(a, "getContext", t::GET_CONTEXT);
    f.declare_method(PRIVATE | NATIVE, "getContext", panel_ui::CONTEXT);
    f.declare_method(a, "paintBorder", t::PAINT_BOUNDARY);
    for k in ["update", "paint"] {
        f.declare_method(a, k, b::PAINT);
    }
    f.declare_method(p, "paint", t::PAINT_CONTEXT);
    if n == TOOL {
        f.declare_field(0, "handleIcon", component::ICON_TYPE);
        f.declare_field(0, "contentRect", RECT);
        for (key, _, getter) in REGIONS {
            f.declare_field(PRIVATE, key, synth::STYLE_REF);
            f.declare_method(NATIVE, getter, panel_ui::CONTEXT);
        }
        for k in [
            "setBorderToNonRollover",
            "setBorderToRollover",
            "setBorderToNormal",
        ] {
            f.declare_method(p, k, metal_toolbar::COMP);
        }
        for (k, d) in [
            ("createToolBarContListener", TOOLS),
            ("createLayout", CREATE_LAYOUT),
            ("paintContent", CONTENT),
            ("paintDragWindow", "(Ljava/awt/Graphics;)V"),
        ] {
            f.declare_method(p, k, d);
        }
    }
}
