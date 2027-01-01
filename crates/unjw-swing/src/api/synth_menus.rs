//! Menu-related delegates sharing Synth contexts, plus BasicPopupMenuUI.
use super::{menu_ui as ui, text_views::themes as t, *};
pub const BASIC: &str = "javax/swing/plaf/basic/BasicPopupMenuUI";
pub const POPUP: &str = "javax/swing/plaf/synth/SynthPopupMenuUI";
pub const BAR: &str = "javax/swing/plaf/synth/SynthMenuBarUI";
pub const MENU: &str = "javax/swing/plaf/synth/SynthMenuUI";
pub const ITEM: &str = "javax/swing/plaf/synth/SynthMenuItemUI";
pub const CHECK: &str = "javax/swing/plaf/synth/SynthCheckBoxMenuItemUI";
pub const RADIO: &str = "javax/swing/plaf/synth/SynthRadioButtonMenuItemUI";
pub const LAYOUT: &str = "javax/swing/plaf/synth/SynthMenuLayout";
pub const LISTENER: &str = "javax/swing/plaf/basic/BasicPopupMenuUI$BasicPopupMenuListener";
pub const KEYS: &str = "javax/swing/plaf/basic/BasicPopupMenuUI$BasicMenuKeyListener";
pub const ACTION: &str = "javax/swing/plaf/basic/BasicPopupMenuUI$Actions";
pub const INIT: &str = "(Ljavax/swing/plaf/basic/BasicPopupMenuUI;)V";
pub const OWNER: &str = "Ljavax/swing/plaf/basic/BasicPopupMenuUI;";
pub const LAYOUT_INIT: &str = "(Ljava/awt/Container;I)V";
pub const LISTENERS: [(&str, &str, &str, &str); 2] = [
    (
        "popupMenuListener",
        "PopupMenu",
        "Ljavax/swing/event/PopupMenuListener;",
        LISTENER,
    ),
    (
        "menuKeyListener",
        "MenuKey",
        "Ljavax/swing/event/MenuKeyListener;",
        KEYS,
    ),
];
pub fn synth(n: &str) -> bool {
    matches!(n, BAR | POPUP | MENU | ITEM | CHECK | RADIO)
}
pub fn prefix(n: &str) -> &'static str {
    match n {
        BAR => "MenuBar",
        POPUP => "PopupMenu",
        MENU => "Menu",
        CHECK => "CheckBoxMenuItem",
        RADIO => "RadioButtonMenuItem",
        _ => "MenuItem",
    }
}
pub fn binding(n: &str) -> bool {
    matches!(n, LAYOUT | LISTENER | KEYS | ACTION)
}
pub fn handles(n: &str, k: &str) -> bool {
    binding(n) || (n == BASIC || synth(n)) && !matches!(k, "<init>" | "isPopupTrigger")
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    match n {
        LAYOUT => {
            f.super_class = Some(ui::LAYOUT.into());
            f.declare_method(NATIVE, "<init>", LAYOUT_INIT);
        }
        ACTION => {
            f.super_class = Some(action::ACTION.into());
            f.declare_method(NATIVE, "<init>", "(Ljava/lang/String;)V");
            f.declare_method(a, "actionPerformed", button::ACTION_DESC);
        }
        LISTENER | KEYS => {
            f.declare_field(0, "owner", OWNER);
            f.declare_method(NATIVE, "<init>", INIT);
            if n == LISTENER {
                f.interfaces
                    .push("javax/swing/event/PopupMenuListener".into());
                for k in [
                    "popupMenuWillBecomeInvisible",
                    "popupMenuWillBecomeVisible",
                    "popupMenuCanceled",
                ] {
                    f.declare_method(a, k, "(Ljavax/swing/event/PopupMenuEvent;)V");
                }
            } else {
                f.interfaces
                    .push("javax/swing/event/MenuKeyListener".into());
                f.declare_field(0, "menuToOpen", ui::MENU_TYPE);
                for k in ["menuKeyPressed", "menuKeyTyped", "menuKeyReleased"] {
                    f.declare_method(a, k, "(Ljavax/swing/event/MenuKeyEvent;)V");
                }
            }
        }
        _ => unreachable!(),
    }
}
pub(super) fn extend(f: &mut Definition, n: &str) {
    if n != BASIC && !synth(n) {
        return;
    }
    let a = PUBLIC | NATIVE;
    let p = PROTECTED | NATIVE;
    f.declare_method(a | STATIC, "createUI", laf::GET_UI);
    if n == BASIC {
        f.declare_field(PROTECTED, "popupMenu", menu::POPUP_TYPE);
        for (name, _, ty, _) in LISTENERS {
            f.declare_field(PRIVATE, name, ty);
        }
        for k in ["installUI", "uninstallUI"] {
            f.declare_method(a, k, button_ui::UI_ARG);
        }
        for k in ["installKeyboardActions", "uninstallKeyboardActions"] {
            f.declare_method(p, k, "()V");
        }
    }
    if matches!(n, CHECK | RADIO) {
        f.declare_method(p, "getPropertyPrefix", button_ui::PREFIX);
        f.declare_method(a, "paintBorder", t::PAINT_BOUNDARY);
        f.declare_method(a, "update", button_ui::PAINT);
        return;
    }
    for k in [
        "installDefaults",
        "uninstallDefaults",
        "installListeners",
        "uninstallListeners",
    ] {
        f.declare_method(
            if matches!(n, BASIC | POPUP) && k == "installDefaults" {
                a
            } else {
                p
            },
            k,
            "()V",
        );
    }
    if n == BASIC {
        return;
    }
    f.interfaces.extend([
        "java/beans/PropertyChangeListener".into(),
        t::SYNTH_UI.into(),
    ]);
    f.declare_field(PRIVATE, "style", synth::STYLE_REF);
    f.declare_method(PRIVATE | NATIVE, "updateStyle", button_ui::UI_ARG);
    f.declare_method(PRIVATE | NATIVE, "refreshStyle", button_ui::UI_ARG);
    f.declare_method(a, "getContext", t::GET_CONTEXT);
    f.declare_method(NATIVE, "getContext", panel_ui::CONTEXT);
    f.declare_method(a, "propertyChange", menu::FIRE_PROP);
    for k in ["paint", "update"] {
        f.declare_method(a, k, button_ui::PAINT);
    }
    f.declare_method(p, "paint", t::PAINT_CONTEXT);
    f.declare_method(a, "paintBorder", t::PAINT_BOUNDARY);
    if matches!(n, ITEM | MENU) {
        f.declare_field(PRIVATE, "accStyle", synth::STYLE_REF);
        f.declare_method(a, "uninstallUI", button_ui::UI_ARG);
        f.declare_method(p, "getPreferredMenuItemSize", ui::MEASURE);
        f.declare_method(p, "paintBackground", ui::BACK);
        f.declare_method(p, "paintText", ui::TEXT);
        f.declare_method(NATIVE, "acceleratorContext", panel_ui::CONTEXT);
        f.declare_method(NATIVE, "installItemStyle", button_ui::UI_ARG);
    }
}
