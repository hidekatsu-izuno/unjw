use super::*;
pub(crate) const MODEL: &str = "javax/swing/colorchooser/DefaultColorSelectionModel";
pub(crate) const API: &str = "javax/swing/colorchooser/ColorSelectionModel";
pub(crate) const COLOR_TYPE: &str = "Ljava/awt/Color;";
pub(crate) fn binding(name: &str) -> bool {
    matches!(
        name,
        MODEL | CHOOSER | RELAY | ENABLED | FACTORY | PANEL_BASE | CHANNELS | SWATCHES | PREVIEW
    )
}
pub(super) fn declare(f: &mut ClassFile, name: &str) -> bool {
    if !binding(name) {
        return false;
    }
    if name != MODEL {
        panels(f, name);
        return true;
    }
    f.interfaces
        .extend([API.into(), "java/io/Serializable".into()]);
    f.declare_field(
        PROTECTED | TRANSIENT,
        "changeEvent",
        "Ljavax/swing/event/ChangeEvent;",
    );
    f.declare_field(PROTECTED, "listenerList", spinner::REG_TYPE);
    f.declare_field(PRIVATE, "selectedColor", COLOR_TYPE);
    for (key, desc) in [
        ("<init>", "()V"),
        ("<init>", "(Ljava/awt/Color;)V"),
        ("getSelectedColor", "()Ljava/awt/Color;"),
        ("setSelectedColor", "(Ljava/awt/Color;)V"),
        ("addChangeListener", spinner::CHANGE_DESC),
        ("removeChangeListener", spinner::CHANGE_DESC),
        (
            "getChangeListeners",
            "()[Ljavax/swing/event/ChangeListener;",
        ),
    ] {
        f.declare_method(PUBLIC | NATIVE, key, desc);
    }
    f.declare_method(PROTECTED | NATIVE, "fireStateChanged", "()V");
    true
}

pub(crate) const CHOOSER: &str = "javax/swing/JColorChooser";
pub(crate) const CHOOSER_API: &str = "Ljavax/swing/JColorChooser;";
pub(crate) const FACTORY: &str = "javax/swing/colorchooser/ColorChooserComponentFactory";
pub(crate) const PANEL_BASE: &str = "javax/swing/colorchooser/AbstractColorChooserPanel";
pub(crate) const SWATCHES: &str = "javax/swing/colorchooser/DefaultSwatchChooserPanel";
pub(crate) const CHANNELS: &str = "javax/swing/colorchooser/ColorChooserPanel";
pub(crate) const PREVIEW: &str = "javax/swing/colorchooser/DefaultPreviewPanel";
pub(crate) const ENABLED: &str =
    "javax/swing/colorchooser/AbstractColorChooserPanel$EnabledListener";
pub(crate) const ENABLED_INIT: &str = "(Ljavax/swing/colorchooser/AbstractColorChooserPanel;)V";
pub(crate) const PANEL_TYPE: &str = "Ljavax/swing/colorchooser/AbstractColorChooserPanel;";
pub(crate) const PROPERTY_LISTENER: &str = "Ljava/beans/PropertyChangeListener;";
pub(crate) const RELAY: &str = "javax/swing/JColorChooser$ModelListener";
pub(crate) const PANELS: &str = "[Ljavax/swing/colorchooser/AbstractColorChooserPanel;";
pub(crate) const GET_PANELS: &str = "()[Ljavax/swing/colorchooser/AbstractColorChooserPanel;";
pub(crate) const SET_PANELS: &str = "([Ljavax/swing/colorchooser/AbstractColorChooserPanel;)V";
pub(crate) const MODEL_TYPE: &str = "Ljavax/swing/colorchooser/ColorSelectionModel;";
pub(crate) const GET_MODEL: &str = "()Ljavax/swing/colorchooser/ColorSelectionModel;";
pub(crate) const SET_MODEL: &str = "(Ljavax/swing/colorchooser/ColorSelectionModel;)V";
pub(crate) const INSTALL: &str = "(Ljavax/swing/JColorChooser;)V";
pub(crate) const GET_COLOR: &str = "()Ljava/awt/Color;";
pub(crate) const SET_COLOR: &str = "(Ljava/awt/Color;)V";
pub(crate) const GET_PREVIEW: &str = "()Ljavax/swing/JComponent;";
pub(crate) const SET_PREVIEW: &str = "(Ljavax/swing/JComponent;)V";
fn panels(f: &mut ClassFile, name: &str) {
    let a = PUBLIC | NATIVE;
    let string = "()Ljava/lang/String;";
    match name {
        FACTORY => {
            f.declare_method(a | STATIC, "getDefaultChooserPanels", GET_PANELS);
            f.declare_method(a | STATIC, "getPreviewPanel", GET_PREVIEW);
        }
        ENABLED => {
            f.access = FINAL;
            f.interfaces
                .push("java/beans/PropertyChangeListener".into());
            f.declare_field(PRIVATE, "panel", PANEL_TYPE);
            f.declare_method(NATIVE, "<init>", ENABLED_INIT);
            f.declare_method(a, "propertyChange", "(Ljava/beans/PropertyChangeEvent;)V");
        }
        RELAY => {
            f.access = FINAL;
            f.interfaces.push("javax/swing/event/ChangeListener".into());
            f.declare_field(PRIVATE, "chooser", CHOOSER_API);
            f.declare_method(NATIVE, "<init>", INSTALL);
            f.declare_method(a, "stateChanged", spinner::CHANGE_EVENT);
        }
        PREVIEW => {
            f.declare_field(PRIVATE, "oldColor", COLOR_TYPE);
            f.declare_field(PRIVATE, "sampleText", "Ljava/lang/String;");
            f.declare_method(a, "getPreferredSize", "()Ljava/awt/Dimension;");
            f.declare_method(a, "paintComponent", "(Ljava/awt/Graphics;)V");
            f.super_class = Some(component::PANEL.into());
            f.access &= !PUBLIC;
            f.declare_method(NATIVE, "<init>", "()V");
        }
        CHOOSER => {
            f.super_class = Some(component::COMPONENT.into());
            f.interfaces.push("javax/accessibility/Accessible".into());
            for (prop, value, ty) in [
                ("SELECTION_MODEL_PROPERTY", "selectionModel", MODEL_TYPE),
                ("CHOOSER_PANELS_PROPERTY", "chooserPanels", PANELS),
                (
                    "PREVIEW_PANEL_PROPERTY",
                    "previewPanel",
                    "Ljavax/swing/JComponent;",
                ),
            ] {
                string_constant(f, PUBLIC, prop, value);
                f.declare_field(PRIVATE, value, ty);
            }
            f.declare_field(PRIVATE, "relay", "Ljavax/swing/event/ChangeListener;");
            f.declare_field(PRIVATE, "dragEnabled", "Z");
            for desc in ["()V", SET_MODEL, SET_COLOR] {
                f.declare_method(a, "<init>", desc);
            }
            for (key, desc) in [
                ("getUI", "()Ljavax/swing/plaf/ColorChooserUI;"),
                ("setUI", "(Ljavax/swing/plaf/ColorChooserUI;)V"),
                ("getUIClassID", string),
                ("updateUI", "()V"),
                ("getColor", GET_COLOR),
                ("setColor", SET_COLOR),
                ("setColor", "(III)V"),
                ("setColor", "(I)V"),
                ("getSelectionModel", GET_MODEL),
                ("setSelectionModel", SET_MODEL),
                ("getChooserPanels", GET_PANELS),
                ("setChooserPanels", SET_PANELS),
                (
                    "addChooserPanel",
                    "(Ljavax/swing/colorchooser/AbstractColorChooserPanel;)V",
                ),
                (
                    "removeChooserPanel",
                    "(Ljavax/swing/colorchooser/AbstractColorChooserPanel;)Ljavax/swing/colorchooser/AbstractColorChooserPanel;",
                ),
                ("getPreviewPanel", GET_PREVIEW),
                ("setPreviewPanel", SET_PREVIEW),
                ("getDragEnabled", "()Z"),
                ("setDragEnabled", "(Z)V"),
            ] {
                f.declare_method(a, key, desc);
            }
            f.declare_method(
                a | BRIDGE | SYNTHETIC,
                "getUI",
                "()Ljavax/swing/plaf/ComponentUI;",
            );
        }
        _ => {
            let base = name == PANEL_BASE;
            if base {
                f.super_class = Some(component::PANEL.into());
                f.access |= super::ABSTRACT;
                string_constant(
                    f,
                    PUBLIC,
                    "TRANSPARENCY_ENABLED_PROPERTY",
                    "TransparencyEnabled",
                );
                f.declare_field(PRIVATE, "chooser", CHOOSER_API);
                f.declare_field(PRIVATE, "enabledListener", PROPERTY_LISTENER);
                f.declare_method(PROTECTED | NATIVE, "<init>", "()V");
                f.declare_method(PROTECTED | NATIVE, "getColorFromModel", GET_COLOR);
                for (key, desc) in [
                    ("installChooserPanel", INSTALL),
                    ("uninstallChooserPanel", INSTALL),
                    ("getColorSelectionModel", GET_MODEL),
                    ("paint", "(Ljava/awt/Graphics;)V"),
                ] {
                    f.declare_method(a, key, desc);
                }
            } else {
                f.super_class = Some(PANEL_BASE.into());
                f.access &= !PUBLIC;
                f.declare_field(PRIVATE, "panelIndex", "I");
                f.declare_field(PRIVATE, "transparent", "Z");
                f.declare_field(PRIVATE, "selected", COLOR_TYPE);
                f.declare_method(NATIVE, "<init>", "(I)V");
            }
            let kind = if base { super::ABSTRACT } else { NATIVE };
            f.declare_method(PROTECTED | kind, "buildChooser", "()V");
            for (key, desc) in [
                ("getSmallDisplayIcon", "()Ljavax/swing/Icon;"),
                ("getLargeDisplayIcon", "()Ljavax/swing/Icon;"),
                ("updateChooser", "()V"),
                ("getDisplayName", string),
            ] {
                f.declare_method(PUBLIC | kind, key, desc);
            }
            for (key, desc) in [
                ("getMnemonic", "()I"),
                ("getDisplayedMnemonicIndex", "()I"),
                ("isColorTransparencySelectionEnabled", "()Z"),
                ("setColorTransparencySelectionEnabled", "(Z)V"),
            ] {
                f.declare_method(a, key, desc);
            }
        }
    }
}
