use super::*;
pub const MANAGER: &str = "javax/swing/UIManager";
pub const INFO: &str = "javax/swing/UIManager$LookAndFeelInfo";
pub const INFO_ARRAY: &str = "[Ljavax/swing/UIManager$LookAndFeelInfo;";
pub const LAF: &str = "javax/swing/LookAndFeel";
pub const BASIC: &str = "javax/swing/plaf/basic/BasicLookAndFeel";
pub const METAL: &str = "javax/swing/plaf/metal/MetalLookAndFeel";
pub const SYNTH: &str = "javax/swing/plaf/synth/SynthLookAndFeel";
pub const NIMBUS: &str = "javax/swing/plaf/nimbus/NimbusLookAndFeel";
pub const MULTI: &str = "javax/swing/plaf/multi/MultiLookAndFeel";
pub const DEFAULTS: &str = "javax/swing/UIDefaults";
pub const UI: &str = "javax/swing/plaf/ComponentUI";
pub const BUTTON_UI: &str = "javax/swing/plaf/ButtonUI";
pub const LABEL_UI: &str = "javax/swing/plaf/LabelUI";
pub const DELEGATES: &str = "Ljava/util/Vector;";
pub const CREATE_UIS: &str = "(Ljavax/swing/plaf/ComponentUI;Ljava/util/Vector;Ljavax/swing/JComponent;)Ljavax/swing/plaf/ComponentUI;";
pub const UIS_TO_ARRAY: &str = "(Ljava/util/Vector;)[Ljavax/swing/plaf/ComponentUI;";
pub const MULTI_COMPONENTS: [(&str, &str); 20] = [
    (super::option_pane::PANE, "javax/swing/plaf/multi/MultiOptionPaneUI"),
    (super::filechooser::widget::CHOOSER, "javax/swing/plaf/multi/MultiFileChooserUI"),
    (super::frame::desktop::PANE, "javax/swing/plaf/multi/MultiDesktopPaneUI"),
    (
        super::split::PANE,
        "javax/swing/plaf/multi/MultiSplitPaneUI",
    ),
    (
        super::tabbed::PANE,
        "javax/swing/plaf/multi/MultiTabbedPaneUI",
    ),
    (super::combo::BOX, "javax/swing/plaf/multi/MultiComboBoxUI"),
    (super::jlist::WIDGET, "javax/swing/plaf/multi/MultiListUI"),
    (
        "javax/swing/JScrollPane",
        "javax/swing/plaf/multi/MultiScrollPaneUI",
    ),
    (
        "javax/swing/JViewport",
        "javax/swing/plaf/multi/MultiViewportUI",
    ),
    (
        "javax/swing/JColorChooser",
        "javax/swing/plaf/multi/MultiColorChooserUI",
    ),
    (
        "javax/swing/JPopupMenu",
        "javax/swing/plaf/multi/MultiPopupMenuUI",
    ),
    (
        "javax/swing/AbstractButton",
        "javax/swing/plaf/multi/MultiButtonUI",
    ),
    ("javax/swing/JLabel", "javax/swing/plaf/multi/MultiLabelUI"),
    (
        "javax/swing/JSpinner",
        "javax/swing/plaf/multi/MultiSpinnerUI",
    ),
    (
        "javax/swing/JProgressBar",
        "javax/swing/plaf/multi/MultiProgressBarUI",
    ),
    (
        "javax/swing/JSlider",
        "javax/swing/plaf/multi/MultiSliderUI",
    ),
    (
        "javax/swing/JScrollBar",
        "javax/swing/plaf/multi/MultiScrollBarUI",
    ),
    ("javax/swing/JPanel", "javax/swing/plaf/multi/MultiPanelUI"),
    (
        "javax/swing/JToolTip",
        "javax/swing/plaf/multi/MultiToolTipUI",
    ),
    (
        "javax/swing/JSeparator",
        "javax/swing/plaf/multi/MultiSeparatorUI",
    ),
];
pub fn multi_parent(name: &str) -> Option<&'static str> {
    macro_rules! delegates { ($($ty:literal),*) => {
        match name { $(concat!("javax/swing/plaf/multi/Multi",$ty,"UI") => Some(concat!("javax/swing/plaf/",$ty,"UI")),)* _=>None }
    }}
    delegates!(
        "Button",
        "ColorChooser",
        "ComboBox",
        "DesktopIcon",
        "DesktopPane",
        "FileChooser",
        "InternalFrame",
        "Label",
        "List",
        "MenuBar",
        "MenuItem",
        "OptionPane",
        "Panel",
        "PopupMenu",
        "ProgressBar",
        "RootPane",
        "ScrollBar",
        "ScrollPane",
        "Separator",
        "Slider",
        "Spinner",
        "SplitPane",
        "TabbedPane",
        "TableHeader",
        "Table",
        "Text",
        "ToolBar",
        "ToolTip",
        "Tree",
        "Viewport"
    )
}
pub const UI_ARRAY: &str = "[Ljavax/swing/plaf/ComponentUI;";
pub const GET_UI: &str = "(Ljavax/swing/JComponent;)Ljavax/swing/plaf/ComponentUI;";
pub const GET_DEFAULTS: &str = "()Ljavax/swing/UIDefaults;";
pub const GET_LAF: &str = "()Ljavax/swing/LookAndFeel;";
pub const SET_LAF: &str = "(Ljavax/swing/LookAndFeel;)V";
pub const GET_TEXT: &str = "()Ljava/lang/String;";
pub const UI_CLASSES: [(&str, &str, &str); 43] = [
    (
        "ButtonUI",
        "javax/swing/plaf/metal/MetalButtonUI",
        "javax/swing/plaf/synth/SynthButtonUI",
    ),
    (
        "ToggleButtonUI",
        "javax/swing/plaf/metal/MetalToggleButtonUI",
        "javax/swing/plaf/synth/SynthToggleButtonUI",
    ),
    (
        "RadioButtonUI",
        "javax/swing/plaf/metal/MetalRadioButtonUI",
        "javax/swing/plaf/synth/SynthRadioButtonUI",
    ),
    (
        "CheckBoxUI",
        "javax/swing/plaf/metal/MetalCheckBoxUI",
        "javax/swing/plaf/synth/SynthCheckBoxUI",
    ),
    (
        "LabelUI",
        "javax/swing/plaf/metal/MetalLabelUI",
        "javax/swing/plaf/synth/SynthLabelUI",
    ),
    (
        "PanelUI",
        "javax/swing/plaf/basic/BasicPanelUI",
        "javax/swing/plaf/synth/SynthPanelUI",
    ),
    (
        "SeparatorUI",
        "javax/swing/plaf/metal/MetalSeparatorUI",
        "javax/swing/plaf/synth/SynthSeparatorUI",
    ),
    ("ToolTipUI", super::tip_ui::METAL, super::tip_ui::SYNTH),
    (
        "PopupMenuUI",
        "javax/swing/plaf/basic/BasicPopupMenuUI",
        "javax/swing/plaf/synth/SynthPopupMenuUI",
    ),
    (
        "SpinnerUI",
        "javax/swing/plaf/basic/BasicSpinnerUI",
        "javax/swing/plaf/synth/SynthSpinnerUI",
    ),
    (
        "ProgressBarUI",
        "javax/swing/plaf/metal/MetalProgressBarUI",
        "javax/swing/plaf/synth/SynthProgressBarUI",
    ),
    (
        "SliderUI",
        "javax/swing/plaf/metal/MetalSliderUI",
        "javax/swing/plaf/synth/SynthSliderUI",
    ),
    (
        "ScrollBarUI",
        "javax/swing/plaf/metal/MetalScrollBarUI",
        "javax/swing/plaf/synth/SynthScrollBarUI",
    ),
    (
        "ColorChooserUI",
        "javax/swing/plaf/basic/BasicColorChooserUI",
        "javax/swing/plaf/synth/SynthColorChooserUI",
    ),
    (
        "ScrollPaneUI",
        "javax/swing/plaf/metal/MetalScrollPaneUI",
        "javax/swing/plaf/synth/SynthScrollPaneUI",
    ),
    (
        "ViewportUI",
        "javax/swing/plaf/basic/BasicViewportUI",
        "javax/swing/plaf/synth/SynthViewportUI",
    ),
    (
        "RootPaneUI",
        "javax/swing/plaf/metal/MetalRootPaneUI",
        "javax/swing/plaf/synth/SynthRootPaneUI",
    ),
    (
        "MenuBarUI",
        "javax/swing/plaf/metal/MetalMenuBarUI",
        "javax/swing/plaf/synth/SynthMenuBarUI",
    ),
    (
        "MenuItemUI",
        "javax/swing/plaf/basic/BasicMenuItemUI",
        "javax/swing/plaf/synth/SynthMenuItemUI",
    ),
    (
        "CheckBoxMenuItemUI",
        "javax/swing/plaf/basic/BasicCheckBoxMenuItemUI",
        "javax/swing/plaf/synth/SynthCheckBoxMenuItemUI",
    ),
    (
        "RadioButtonMenuItemUI",
        "javax/swing/plaf/basic/BasicRadioButtonMenuItemUI",
        "javax/swing/plaf/synth/SynthRadioButtonMenuItemUI",
    ),
    (
        "MenuUI",
        "javax/swing/plaf/basic/BasicMenuUI",
        "javax/swing/plaf/synth/SynthMenuUI",
    ),
    (
        "PopupMenuSeparatorUI",
        "javax/swing/plaf/metal/MetalPopupMenuSeparatorUI",
        "javax/swing/plaf/synth/SynthSeparatorUI",
    ),
    ("ListUI", super::jlist::BASIC, super::jlist::SYNTH),
    ("ToolBarUI", super::toolbar::METAL, super::toolbar::SYNTH),
    (
        "ToolBarSeparatorUI",
        super::toolbar::BASIC_SEP,
        "javax/swing/plaf/synth/SynthSeparatorUI",
    ),
    ("TabbedPaneUI", super::tabbed::METAL, super::tabbed::SYNTH),
    ("ComboBoxUI", super::combo::METAL, super::combo::SYNTH),
    ("SplitPaneUI", super::split::METAL, super::split::SYNTH),
    (
        "TableHeaderUI",
        super::table_header::BASIC,
        super::table_header::SYNTH,
    ),
    ("TreeUI", super::tree_ui::METAL, super::tree_ui::SYNTH),
    ("TableUI", super::table_ui::BASIC, super::table_ui::SYNTH),
    ("OptionPaneUI", super::option_pane::BASIC, super::option_pane::SYNTH),
    ("FileChooserUI", super::filechooser::widget::METAL, super::filechooser::widget::SYNTH_IMPL),
    ("DesktopPaneUI", super::frame::desktop::BASIC, super::frame::desktop::SYNTH),
    ("TextFieldUI",super::text_views::themes::METAL,super::text_views::themes::FIELD),
    ("TextAreaUI",super::text_views::delegates::AREA,super::text_views::themes::AREA),
    ("PasswordFieldUI",super::text_views::delegates::PASSWORD,super::text_views::themes::PASSWORD),
    ("FormattedTextFieldUI",super::text_views::delegates::FORMATTED,super::text_views::themes::FORMATTED),
    ("EditorPaneUI",super::text_views::delegates::EDITOR,super::text_views::themes::EDITOR),
    ("TextPaneUI",super::text_views::delegates::RICH,super::text_views::themes::RICH),
    ("InternalFrameUI",super::frame::internal::METAL,super::frame::internal::SYNTH),
    ("DesktopIconUI",super::frame::desktop::icon::METAL,super::frame::desktop::icon::SYNTH),
];
pub fn ui_parent(name: &str) -> Option<&'static str> {
    const B: &str = "javax/swing/plaf/basic/BasicButtonUI";
    const T: &str = "javax/swing/plaf/basic/BasicToggleButtonUI";
    const R: &str = "javax/swing/plaf/basic/BasicRadioButtonUI";
    const L: &str = "javax/swing/plaf/basic/BasicLabelUI";
    Some(match name {
        super::separator_ui::POPUP => super::separator_ui::BASIC,
        super::option_pane::BASIC => super::option_pane::UI,
        super::option_pane::SYNTH => super::option_pane::BASIC,
        super::tip_ui::BASIC => super::tip_ui::UI,
        super::tip_ui::METAL | super::tip_ui::SYNTH => super::tip_ui::BASIC,
        super::tree_ui::BASIC => super::tree_ui::UI,
        super::tree_ui::METAL | super::tree_ui::SYNTH => super::tree_ui::BASIC,
        super::table_ui::BASIC => super::table_ui::UI,
        super::table_ui::SYNTH => super::table_ui::BASIC,
        "javax/swing/plaf/basic/BasicColorChooserUI" => "javax/swing/plaf/ColorChooserUI",
        "javax/swing/plaf/synth/SynthColorChooserUI" => {
            "javax/swing/plaf/basic/BasicColorChooserUI"
        }
        super::table_header::BASIC => super::table_header::UI,
        super::table_header::SYNTH => super::table_header::BASIC,
        super::split::BASIC => super::split::UI,
        super::split::METAL | super::split::SYNTH => super::split::BASIC,
        super::toolbar::BASIC => super::toolbar::UI,
        super::toolbar::METAL | super::toolbar::SYNTH => super::toolbar::BASIC,
        super::toolbar::BASIC_SEP => "javax/swing/plaf/basic/BasicSeparatorUI",
        super::tabbed::BASIC => super::tabbed::UI,
        super::tabbed::METAL | super::tabbed::SYNTH => super::tabbed::BASIC,
        super::combo::BASIC => super::combo::UI,
        super::combo::METAL | super::combo::SYNTH => super::combo::BASIC,
        super::jlist::BASIC => super::jlist::TYPE_UI,
        super::jlist::SYNTH => super::jlist::BASIC,
        BUTTON_UI | LABEL_UI => UI,
        "javax/swing/plaf/MenuItemUI" => BUTTON_UI,
        _ if delegate_methods(name).is_some() => UI,
        "javax/swing/plaf/basic/BasicSpinnerUI" => "javax/swing/plaf/SpinnerUI",
        "javax/swing/plaf/synth/SynthSpinnerUI" => "javax/swing/plaf/basic/BasicSpinnerUI",
        "javax/swing/plaf/basic/BasicProgressBarUI" => "javax/swing/plaf/ProgressBarUI",
        "javax/swing/plaf/synth/SynthProgressBarUI"
        | "javax/swing/plaf/metal/MetalProgressBarUI" => {
            "javax/swing/plaf/basic/BasicProgressBarUI"
        }
        "javax/swing/plaf/basic/BasicSliderUI" => "javax/swing/plaf/SliderUI",
        "javax/swing/plaf/synth/SynthSliderUI" | "javax/swing/plaf/metal/MetalSliderUI" => {
            "javax/swing/plaf/basic/BasicSliderUI"
        }
        "javax/swing/plaf/basic/BasicScrollBarUI" => "javax/swing/plaf/ScrollBarUI",
        "javax/swing/plaf/synth/SynthScrollBarUI" | "javax/swing/plaf/metal/MetalScrollBarUI" => {
            "javax/swing/plaf/basic/BasicScrollBarUI"
        }
        "javax/swing/plaf/basic/BasicRootPaneUI" => "javax/swing/plaf/RootPaneUI",
        "javax/swing/plaf/metal/MetalRootPaneUI" | "javax/swing/plaf/synth/SynthRootPaneUI" => {
            "javax/swing/plaf/basic/BasicRootPaneUI"
        }
        "javax/swing/plaf/basic/BasicMenuBarUI" => "javax/swing/plaf/MenuBarUI",
        "javax/swing/plaf/metal/MetalMenuBarUI" | "javax/swing/plaf/synth/SynthMenuBarUI" => {
            "javax/swing/plaf/basic/BasicMenuBarUI"
        }
        "javax/swing/plaf/basic/BasicMenuItemUI" => "javax/swing/plaf/MenuItemUI",
        "javax/swing/plaf/synth/SynthMenuItemUI" => "javax/swing/plaf/basic/BasicMenuItemUI",
        "javax/swing/plaf/basic/BasicCheckBoxMenuItemUI"
        | "javax/swing/plaf/basic/BasicRadioButtonMenuItemUI" => {
            "javax/swing/plaf/basic/BasicMenuItemUI"
        }
        "javax/swing/plaf/synth/SynthCheckBoxMenuItemUI"
        | "javax/swing/plaf/synth/SynthRadioButtonMenuItemUI" => {
            "javax/swing/plaf/synth/SynthMenuItemUI"
        }
        "javax/swing/plaf/metal/MetalPopupMenuSeparatorUI" => {
            "javax/swing/plaf/metal/MetalSeparatorUI"
        }
        "javax/swing/plaf/basic/BasicMenuUI" => "javax/swing/plaf/basic/BasicMenuItemUI",
        "javax/swing/plaf/synth/SynthMenuUI" => "javax/swing/plaf/basic/BasicMenuUI",
        B => BUTTON_UI,
        T => B,
        R => T,
        "javax/swing/plaf/basic/BasicCheckBoxUI" => R,
        L => LABEL_UI,
        "javax/swing/plaf/basic/BasicScrollPaneUI" => "javax/swing/plaf/ScrollPaneUI",
        "javax/swing/plaf/metal/MetalScrollPaneUI" | "javax/swing/plaf/synth/SynthScrollPaneUI" => {
            "javax/swing/plaf/basic/BasicScrollPaneUI"
        }
        "javax/swing/plaf/basic/BasicViewportUI" => "javax/swing/plaf/ViewportUI",
        "javax/swing/plaf/synth/SynthViewportUI" => "javax/swing/plaf/ViewportUI",
        "javax/swing/plaf/basic/BasicPanelUI" => "javax/swing/plaf/PanelUI",
        "javax/swing/plaf/synth/SynthPanelUI" => "javax/swing/plaf/basic/BasicPanelUI",
        "javax/swing/plaf/basic/BasicSeparatorUI" | "javax/swing/plaf/synth/SynthSeparatorUI" => {
            "javax/swing/plaf/SeparatorUI"
        }
        "javax/swing/plaf/metal/MetalSeparatorUI" => "javax/swing/plaf/basic/BasicSeparatorUI",
        "javax/swing/plaf/metal/MetalButtonUI" | "javax/swing/plaf/synth/SynthButtonUI" => B,
        "javax/swing/plaf/metal/MetalToggleButtonUI" => T,
        "javax/swing/plaf/metal/MetalRadioButtonUI" => R,
        "javax/swing/plaf/metal/MetalCheckBoxUI" => UI_CLASSES[2].1,
        "javax/swing/plaf/synth/SynthToggleButtonUI" => UI_CLASSES[0].2,
        "javax/swing/plaf/synth/SynthRadioButtonUI" => UI_CLASSES[1].2,
        "javax/swing/plaf/synth/SynthCheckBoxUI" => UI_CLASSES[2].2,
        "javax/swing/plaf/metal/MetalLabelUI" | "javax/swing/plaf/synth/SynthLabelUI" => L,
        "javax/swing/plaf/basic/BasicPopupMenuUI" => POPUP_UI,
        "javax/swing/plaf/synth/SynthPopupMenuUI" => "javax/swing/plaf/basic/BasicPopupMenuUI",
        _ => return multi_parent(name),
    })
}
pub fn binding(name: &str) -> bool {
    matches!(
        name,
        MENU_DRAG
            | LABEL_ACTION
            | POPUP
            | FACTORY
            | MANAGER
            | INFO
            | LAF
            | BASIC
            | METAL
            | SYNTH
            | NIMBUS
            | MULTI
            | super::defaults::LAYERS
            | DEFAULTS
            | UI
    ) || ui_parent(name).is_some()
}
pub(super) fn declare(f: &mut Definition, name: &str) -> bool {
    let a = PUBLIC | NATIVE;
    match name {
        MENU_DRAG => {
            f.interfaces
                .push("javax/swing/event/MenuDragMouseListener".into());
            f.declare_field(PRIVATE, "item", "Ljavax/swing/JMenuItem;");
            f.declare_field(PRIVATE, "ui", "Ljavax/swing/plaf/basic/BasicMenuItemUI;");
            f.declare_method(a, "<init>", DRAG_INIT);
            for event in menu::ITEM_MOUSE {
                f.declare_method(
                    a,
                    &format!("menuDragMouse{event}"),
                    "(Ljavax/swing/event/MenuDragMouseEvent;)V",
                );
            }
        }
        LABEL_ACTION => label_action(f),
        POPUP => {
            f.declare_method(PROTECTED | NATIVE, "<init>", "()V");
            f.declare_method(PROTECTED | NATIVE, "<init>", POPUP_INIT);
            f.declare_method(a, "show", "()V");
            f.declare_method(a, "hide", "()V");
        }
        FACTORY => {
            f.declare_field(PRIVATE | STATIC, "factory", "Ljavax/swing/PopupFactory;");
            f.declare_method(a, "<init>", "()V");
            f.declare_method(a | STATIC, "getSharedInstance", GET_FACTORY);
            f.declare_method(
                a | STATIC,
                "setSharedInstance",
                "(Ljavax/swing/PopupFactory;)V",
            );
            f.declare_method(a, "getPopup", GET_POPUP);
            f.declare_method(PROTECTED | NATIVE, "getPopup", GET_HEAVY);
        }
        MANAGER => {
            f.interfaces.push("java/io/Serializable".into());
            f.declare_field(PRIVATE | STATIC, "combined", "Ljavax/swing/UIDefaults;");
            f.declare_field(PRIVATE | STATIC, "tables", super::defaults::TABLES);
            super::defaults::declare(f, true);
            f.declare_field(PRIVATE | STATIC, "look", "Ljavax/swing/LookAndFeel;");
            f.declare_field(PRIVATE | STATIC, "aux", "Ljava/util/Vector;");
            for (key, desc) in [
                (
                    "getInstalledLookAndFeels",
                    "()[Ljavax/swing/UIManager$LookAndFeelInfo;",
                ),
                ("getLookAndFeel", GET_LAF),
                ("setLookAndFeel", SET_LAF),
                ("setLookAndFeel", "(Ljava/lang/String;)V"),
                ("getSystemLookAndFeelClassName", GET_TEXT),
                ("getCrossPlatformLookAndFeelClassName", GET_TEXT),
                ("getUI", GET_UI),
                ("getLookAndFeelDefaults", GET_DEFAULTS),
                ("getDefaults", GET_DEFAULTS),
                ("addAuxiliaryLookAndFeel", SET_LAF),
                ("removeAuxiliaryLookAndFeel", "(Ljavax/swing/LookAndFeel;)Z"),
                ("getAuxiliaryLookAndFeels", "()[Ljavax/swing/LookAndFeel;"),
            ] {
                f.declare_method(a | STATIC, key, desc);
            }
        }
        INFO => {
            f.declare_method(a, "<init>", "(Ljava/lang/String;Ljava/lang/String;)V");
            for key in ["Name", "ClassName"] {
                f.declare_field(PRIVATE, key, "Ljava/lang/String;");
                f.declare_method(a, &format!("get{key}"), GET_TEXT);
            }
        }
        LAF | BASIC | SYNTH | METAL | NIMBUS | MULTI => {
            if name == SYNTH { super::synth::extend_laf(f); }
            if name == NIMBUS { super::nimbus::extend_laf(f); }
            if matches!(name, LAF | BASIC) {
                f.access |= ABSTRACT;
            }
            if name != LAF {
                f.super_class = Some(
                    match name {
                        BASIC | MULTI => LAF,
                        NIMBUS => SYNTH,
                        _ => BASIC,
                    }
                    .into(),
                );
            }
            f.declare_method(
                if matches!(name,LAF|BASIC) { PROTECTED | NATIVE } else { a },
                "<init>",
                "()V",
            );
            if matches!(name, LAF | METAL) {
                f.declare_method(a, "getSupportsWindowDecorations", "()Z");
            }
            if name == LAF {
                f.declare_method(
                    PUBLIC | NATIVE | STATIC,
                    "installProperty",
                    "(Ljavax/swing/JComponent;Ljava/lang/String;Ljava/lang/Object;)V",
                );
                super::look_keys::methods(f);
            }
            if name == MULTI {
                f.declare_method(a, "getDefaults", GET_DEFAULTS);
                f.declare_method(a | STATIC, "createUIs", CREATE_UIS);
                f.declare_method(PROTECTED | NATIVE | STATIC, "uisToArray", UIS_TO_ARRAY);
            }
            if matches!(name, LAF | METAL) {
                f.declare_field(PRIVATE | STATIC, "layoutStyle", super::style::STYLE_TYPE);
                f.declare_method(a, "getLayoutStyle", super::style::GET);
            }
            if matches!(name, LAF | METAL | NIMBUS) {
                f.declare_method(a, "getDisabledIcon", DISABLED_ICON);
                if name != NIMBUS {
                    f.declare_method(a, "getDisabledSelectedIcon", DISABLED_ICON);
                }
            }
            if name == LAF {
                for (key, desc) in [
                    (
                        "installColors",
                        "(Ljavax/swing/JComponent;Ljava/lang/String;Ljava/lang/String;)V",
                    ),
                    (
                        "installColorsAndFont",
                        "(Ljavax/swing/JComponent;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V",
                    ),
                    (
                        "installBorder",
                        "(Ljavax/swing/JComponent;Ljava/lang/String;)V",
                    ),
                    ("uninstallBorder", "(Ljavax/swing/JComponent;)V"),
                ] {
                    f.declare_method(a | STATIC, key, desc);
                }
                f.declare_field(PRIVATE, "defaults", "Ljavax/swing/UIDefaults;");
                for key in ["initialize", "uninitialize"] {
                    f.declare_method(a, key, "()V");
                }
                f.declare_method(a, "getDefaults", GET_DEFAULTS);
            }
            if name != BASIC {
                let access = if name == LAF { PUBLIC | ABSTRACT } else { a };
                for key in ["getName", "getID", "getDescription"] {
                    f.declare_method(access, key, GET_TEXT);
                }
                for key in ["isNativeLookAndFeel", "isSupportedLookAndFeel"] {
                    f.declare_method(access, key, "()Z");
                }
            }
        }
        super::defaults::LAYERS => {
            use super::defaults::{GET, LAYER_CTOR, LOCALIZED, TABLES};
            f.super_class = Some(DEFAULTS.into());
            f.declare_field(PRIVATE, "tables", TABLES);
            for (k, d) in [
                ("<init>", "()V"),
                ("<init>", LAYER_CTOR),
                ("get", GET),
                ("get", LOCALIZED),
                ("remove", GET),
                ("clear", "()V"),
            ] {
                f.declare_method(a, k, d);
            }
        }
        DEFAULTS => {
            super::defaults::declare(f, false);
            f.super_class = Some("java/util/Hashtable".into());
            f.declare_method(a, "<init>", "()V");
            f.declare_method(a, "getUI", GET_UI);
        }
        _ if name == UI || ui_parent(name).is_some() => {
            if let Some(methods) = delegate_methods(name) {
                f.access |= ABSTRACT;
                for &(key, desc) in methods {
                    f.declare_method(PUBLIC | ABSTRACT, key, desc)
                }
            }
            if matches!(name, UI | BUTTON_UI | LABEL_UI) {
                f.access |= ABSTRACT;
            }
            if let Some(parent) = ui_parent(name) {
                f.super_class = Some(parent.into());
            }
            let ctor = if f.access & ABSTRACT != 0 && name != UI {
                PROTECTED | NATIVE
            } else {
                a
            };
            f.declare_method(ctor, "<init>", "()V");
            if matches!(
                name,
                super::split::BASIC | super::split::METAL | super::split::SYNTH
            ) {
                super::split::declare_ui(f, name);
            }
            super::tabbed::ui::extend(f,name);
            if name == super::tabbed::BASIC {
                f.declare_field(PROTECTED, "tabPane", super::tabbed::OWNER);
                for &(key, d) in delegate_methods(super::tabbed::UI).unwrap() {
                    f.declare_method(a, key, d);
                }
                for key in ["installUI", "uninstallUI"] {
                    f.declare_method(a, key, "(Ljavax/swing/JComponent;)V");
                }
                f.declare_method(
                    PROTECTED | NATIVE,
                    "createLayoutManager",
                    "()Ljava/awt/LayoutManager;",
                );
            }
            if matches!(name,super::combo::BASIC|super::combo::METAL){super::combo::ui::declare(f,name);}
            if name == super::combo::SYNTH {super::combo::synth::declare(f,name);}
            if name == super::combo::BASIC {
                f.declare_field(PROTECTED, "comboBox", super::combo::BOX_TYPE);
                f.declare_field(PROTECTED, "popup", super::combo::POPUP_TYPE);
                f.declare_field(PROTECTED, "listBox", super::jlist::LTYPE);
                f.declare_method(PROTECTED | NATIVE, "createPopup", super::combo::READ_POPUP);
                for &(k, d) in COMPONENT_METHODS {
                    if k.starts_with("getAccessibleChild") {
                        f.declare_method(a, k, d);
                    }
                }
                for &(k, d) in delegate_methods(super::combo::UI).unwrap() {
                    f.declare_method(a, k, d);
                }
                for k in ["installUI", "uninstallUI"] {
                    f.declare_method(a, k, "(Ljavax/swing/JComponent;)V");
                }
                f.declare_method(
                    PROTECTED | NATIVE,
                    "createEditor",
                    "()Ljavax/swing/ComboBoxEditor;",
                );
                f.declare_method(
                    PROTECTED | NATIVE,
                    "createRenderer",
                    "()Ljavax/swing/ListCellRenderer;",
                );
            }
            if name == super::combo::METAL {
                f.declare_method(
                    PROTECTED | NATIVE,
                    "createEditor",
                    "()Ljavax/swing/ComboBoxEditor;",
                );
            }
            if name == super::jlist::SYNTH {
                super::synth_views::extend(f,name);
            }
            if name == super::jlist::BASIC {
                super::jlist::input::basic(f);
                f.declare_field(0, "handler", super::jlist::HANDLER_TYPE);
                for &(k, d) in delegate_methods(super::jlist::TYPE_UI).unwrap() {
                    f.declare_method(a, k, d);
                }
                f.declare_method(
                    a,
                    "getPreferredSize",
                    "(Ljavax/swing/JComponent;)Ljava/awt/Dimension;",
                );
                for k in ["installUI", "uninstallUI"] {
                    f.declare_method(a, k, "(Ljavax/swing/JComponent;)V");
                }
            }
            if name == super::scroll::BASIC {
                super::scroll::ui(f);
            }
            if matches!(name, BASIC_SCROLL_BAR | METAL_SCROLL_BAR | SYNTH_SCROLL_BAR) {
                f.declare_method(
                    a,
                    "getPreferredSize",
                    "(Ljavax/swing/JComponent;)Ljava/awt/Dimension;",
                );
            }
            if name == METAL_LABEL {
                f.declare_method(PROTECTED | NATIVE, "paintDisabledText", LABEL_DRAW);
            }
            if name == BASIC_ITEM {
                f.declare_field(PROTECTED, "menuItem", "Ljavax/swing/JMenuItem;");
                f.declare_field(
                    PROTECTED,
                    "menuDragMouseListener",
                    "Ljavax/swing/event/MenuDragMouseListener;",
                );
                f.declare_field(PROTECTED, "oldBorderPainted", "Z");
                for k in ["installUI", "uninstallUI"] {
                    f.declare_method(a, k, "(Ljavax/swing/JComponent;)V");
                }
                f.declare_method(
                    PROTECTED | NATIVE,
                    "createMenuDragMouseListener",
                    CREATE_MENU_DRAG,
                );
                f.declare_method(
                    PROTECTED | NATIVE,
                    "doClick",
                    "(Ljavax/swing/MenuSelectionManager;)V",
                );
            }
            if name == BASIC_LABEL {
                label_ui(f);
                f.declare_method(a, "installUI", "(Ljavax/swing/JComponent;)V");
                f.declare_method(
                    PROTECTED | NATIVE,
                    "installComponents",
                    "(Ljavax/swing/JLabel;)V",
                );
            }
            if name == "javax/swing/plaf/basic/BasicButtonUI" {
                f.declare_field(PROTECTED, "defaultTextIconGap", "I");
                f.declare_field(PROTECTED, "defaultTextShiftOffset", "I");
            }
            super::button_ui::extend(f, name);
            super::metal_buttons::extend(f,name);
            super::metal_toolbar::extend(f,name);
            super::separator_ui::extend(f,name);
            super::panel_ui::extend(f,name);
            super::scrollbar_ui::extend(f,name);
            super::progress_ui::extend(f,name);
            super::scroll_delegates::extend(f,name);
            super::color_ui::extend(f,name);
            super::slider_ui::extend(f,name);
            super::spinner_ui::extend(f,name);
            super::synth_buttons::extend(f,name);
            super::synth_containers::extend(f,name);
            super::synth_labels::extend(f,name);
            super::synth_menus::extend(f,name);
            super::menu_ui::extend(f,name);
            if name == "javax/swing/plaf/basic/BasicPopupMenuUI" {
                f.declare_method(a, "isPopupTrigger", "(Ljava/awt/event/MouseEvent;)Z");
            }
            if name == POPUP_UI || multi_parent(name) == Some(POPUP_UI) {
                for &(key, desc) in POPUP_METHODS {
                    f.declare_method(a, key, desc);
                }
            }
            if name == super::filechooser::widget::UI {
                f.declare_method(a, "getDefaultButton", "(Ljavax/swing/JFileChooser;)Ljavax/swing/JButton;");
            }
            if name == TEXT_DELEGATE || multi_parent(name) == Some(TEXT_DELEGATE) {
                for &(key, desc) in TEXT_EXTRA {
                    f.declare_method(a, key, desc);
                }
                if name == TEXT_DELEGATE {
                    f.declare_method(a,"getToolTipText2D","(Ljavax/swing/text/JTextComponent;Ljava/awt/geom/Point2D;)Ljava/lang/String;");
                }
            }
            if name == UI {
                f.declare_method(a | STATIC, "createUI", GET_UI);
                f.declare_method(a, "getBaseline", "(Ljavax/swing/JComponent;II)I");
                f.declare_method(
                    a,
                    "getBaselineResizeBehavior",
                    "(Ljavax/swing/JComponent;)Ljava/awt/Component$BaselineResizeBehavior;",
                );
            }
            if name == UI || multi_parent(name).is_some() {
                for &(key, desc) in COMPONENT_METHODS {
                    f.declare_method(a, key, desc);
                }
            }
            if let Some(parent) = multi_parent(name) {
                for &(key, desc) in delegate_methods(parent).unwrap_or_default() {
                    f.declare_method(a, key, desc);
                }
                f.declare_field(PROTECTED, "uis", DELEGATES);
                f.declare_method(a | STATIC, "createUI", GET_UI);
                f.declare_method(a, "getUIs", "()[Ljavax/swing/plaf/ComponentUI;");
            }
        }
        _ => return false,
    }
    true
}

// Extension points for UI delegates supplied by an application. Only the
// abstract methods belong here. The component receives the application's
// implementation through normal virtual dispatch.
pub(super) fn delegate_methods(name: &str) -> Option<&'static [(&'static str, &'static str)]> {
    Some(match name.strip_prefix("javax/swing/plaf/")? {
        "ColorChooserUI" | "DesktopIconUI" | "DesktopPaneUI" | "InternalFrameUI" | "MenuBarUI"
        | "MenuItemUI" | "PanelUI" | "PopupMenuUI" | "ProgressBarUI" | "RootPaneUI"
        | "ScrollBarUI" | "ScrollPaneUI" | "SeparatorUI" | "SliderUI" | "SpinnerUI"
        | "TableHeaderUI" | "TableUI" | "ToolBarUI" | "ToolTipUI" | "ViewportUI" => &[],
        "ComboBoxUI" => &[
            ("setPopupVisible", "(Ljavax/swing/JComboBox;Z)V"),
            ("isPopupVisible", "(Ljavax/swing/JComboBox;)Z"),
            ("isFocusTraversable", "(Ljavax/swing/JComboBox;)Z"),
        ],
        "FileChooserUI" => &[
            (
                "getAcceptAllFileFilter",
                "(Ljavax/swing/JFileChooser;)Ljavax/swing/filechooser/FileFilter;",
            ),
            (
                "getFileView",
                "(Ljavax/swing/JFileChooser;)Ljavax/swing/filechooser/FileView;",
            ),
            (
                "getApproveButtonText",
                "(Ljavax/swing/JFileChooser;)Ljava/lang/String;",
            ),
            (
                "getDialogTitle",
                "(Ljavax/swing/JFileChooser;)Ljava/lang/String;",
            ),
            ("rescanCurrentDirectory", "(Ljavax/swing/JFileChooser;)V"),
            (
                "ensureFileIsVisible",
                "(Ljavax/swing/JFileChooser;Ljava/io/File;)V",
            ),
        ],
        "ListUI" => &[
            ("locationToIndex", "(Ljavax/swing/JList;Ljava/awt/Point;)I"),
            ("indexToLocation", "(Ljavax/swing/JList;I)Ljava/awt/Point;"),
            (
                "getCellBounds",
                "(Ljavax/swing/JList;II)Ljava/awt/Rectangle;",
            ),
        ],
        "OptionPaneUI" => &[
            ("selectInitialValue", "(Ljavax/swing/JOptionPane;)V"),
            ("containsCustomComponents", "(Ljavax/swing/JOptionPane;)Z"),
        ],
        "SplitPaneUI" => &[
            ("resetToPreferredSizes", "(Ljavax/swing/JSplitPane;)V"),
            ("setDividerLocation", "(Ljavax/swing/JSplitPane;I)V"),
            ("getDividerLocation", "(Ljavax/swing/JSplitPane;)I"),
            ("getMinimumDividerLocation", "(Ljavax/swing/JSplitPane;)I"),
            ("getMaximumDividerLocation", "(Ljavax/swing/JSplitPane;)I"),
            (
                "finishedPaintingChildren",
                "(Ljavax/swing/JSplitPane;Ljava/awt/Graphics;)V",
            ),
        ],
        "TabbedPaneUI" => &[
            ("tabForCoordinate", "(Ljavax/swing/JTabbedPane;II)I"),
            (
                "getTabBounds",
                "(Ljavax/swing/JTabbedPane;I)Ljava/awt/Rectangle;",
            ),
            ("getTabRunCount", "(Ljavax/swing/JTabbedPane;)I"),
        ],
        "TextUI" => &[
            (
                "modelToView",
                "(Ljavax/swing/text/JTextComponent;I)Ljava/awt/Rectangle;",
            ),
            (
                "modelToView",
                "(Ljavax/swing/text/JTextComponent;ILjavax/swing/text/Position$Bias;)Ljava/awt/Rectangle;",
            ),
            (
                "viewToModel",
                "(Ljavax/swing/text/JTextComponent;Ljava/awt/Point;)I",
            ),
            (
                "viewToModel",
                "(Ljavax/swing/text/JTextComponent;Ljava/awt/Point;[Ljavax/swing/text/Position$Bias;)I",
            ),
            (
                "getNextVisualPositionFrom",
                "(Ljavax/swing/text/JTextComponent;ILjavax/swing/text/Position$Bias;I[Ljavax/swing/text/Position$Bias;)I",
            ),
            ("damageRange", "(Ljavax/swing/text/JTextComponent;II)V"),
            (
                "damageRange",
                "(Ljavax/swing/text/JTextComponent;IILjavax/swing/text/Position$Bias;Ljavax/swing/text/Position$Bias;)V",
            ),
            (
                "getEditorKit",
                "(Ljavax/swing/text/JTextComponent;)Ljavax/swing/text/EditorKit;",
            ),
            (
                "getRootView",
                "(Ljavax/swing/text/JTextComponent;)Ljavax/swing/text/View;",
            ),
        ],
        "TreeUI" => &[
            (
                "getPathBounds",
                "(Ljavax/swing/JTree;Ljavax/swing/tree/TreePath;)Ljava/awt/Rectangle;",
            ),
            (
                "getPathForRow",
                "(Ljavax/swing/JTree;I)Ljavax/swing/tree/TreePath;",
            ),
            (
                "getRowForPath",
                "(Ljavax/swing/JTree;Ljavax/swing/tree/TreePath;)I",
            ),
            ("getRowCount", "(Ljavax/swing/JTree;)I"),
            (
                "getClosestPathForLocation",
                "(Ljavax/swing/JTree;II)Ljavax/swing/tree/TreePath;",
            ),
            ("isEditing", "(Ljavax/swing/JTree;)Z"),
            ("stopEditing", "(Ljavax/swing/JTree;)Z"),
            ("cancelEditing", "(Ljavax/swing/JTree;)V"),
            (
                "startEditingAtPath",
                "(Ljavax/swing/JTree;Ljavax/swing/tree/TreePath;)V",
            ),
            (
                "getEditingPath",
                "(Ljavax/swing/JTree;)Ljavax/swing/tree/TreePath;",
            ),
        ],
        _ => return None,
    })
}

pub const COMPONENT_METHODS: &[(&str, &str)] = &[
    ("installUI", "(Ljavax/swing/JComponent;)V"),
    ("uninstallUI", "(Ljavax/swing/JComponent;)V"),
    ("paint", "(Ljava/awt/Graphics;Ljavax/swing/JComponent;)V"),
    ("update", "(Ljava/awt/Graphics;Ljavax/swing/JComponent;)V"),
    (
        "getPreferredSize",
        "(Ljavax/swing/JComponent;)Ljava/awt/Dimension;",
    ),
    (
        "getMinimumSize",
        "(Ljavax/swing/JComponent;)Ljava/awt/Dimension;",
    ),
    (
        "getMaximumSize",
        "(Ljavax/swing/JComponent;)Ljava/awt/Dimension;",
    ),
    ("contains", "(Ljavax/swing/JComponent;II)Z"),
    ("getAccessibleChildrenCount", "(Ljavax/swing/JComponent;)I"),
    (
        "getAccessibleChild",
        "(Ljavax/swing/JComponent;I)Ljavax/accessibility/Accessible;",
    ),
];
pub const TEXT_DELEGATE: &str = "javax/swing/plaf/TextUI";
const TEXT_EXTRA: &[(&str, &str)] = &[
    (
        "getToolTipText",
        "(Ljavax/swing/text/JTextComponent;Ljava/awt/Point;)Ljava/lang/String;",
    ),
    (
        "modelToView2D",
        "(Ljavax/swing/text/JTextComponent;ILjavax/swing/text/Position$Bias;)Ljava/awt/geom/Rectangle2D;",
    ),
    (
        "viewToModel2D",
        "(Ljavax/swing/text/JTextComponent;Ljava/awt/geom/Point2D;[Ljavax/swing/text/Position$Bias;)I",
    ),
];
pub const POPUP_UI: &str = "javax/swing/plaf/PopupMenuUI";
pub const POPUP: &str = "javax/swing/Popup";
pub const FACTORY: &str = "javax/swing/PopupFactory";
pub const GET_FACTORY: &str = "()Ljavax/swing/PopupFactory;";
pub const POPUP_INIT: &str = "(Ljava/awt/Component;Ljava/awt/Component;II)V";
pub const GET_POPUP: &str = "(Ljava/awt/Component;Ljava/awt/Component;II)Ljavax/swing/Popup;";
pub const GET_HEAVY: &str = "(Ljava/awt/Component;Ljava/awt/Component;IIZ)Ljavax/swing/Popup;";
const POPUP_METHODS: &[(&str, &str)] = &[
    (
        "getPopup",
        "(Ljavax/swing/JPopupMenu;II)Ljavax/swing/Popup;",
    ),
    ("isPopupTrigger", "(Ljava/awt/event/MouseEvent;)Z"),
];
pub const BASIC_SCROLL_BAR: &str = "javax/swing/plaf/basic/BasicScrollBarUI";
pub const METAL_SCROLL_BAR: &str = "javax/swing/plaf/metal/MetalScrollBarUI";
pub const SYNTH_SCROLL_BAR: &str = "javax/swing/plaf/synth/SynthScrollBarUI";
pub const BASIC_LABEL: &str = "javax/swing/plaf/basic/BasicLabelUI";
pub const METAL_LABEL: &str = "javax/swing/plaf/metal/MetalLabelUI";
pub const LABEL_LAYOUT: &str = "(Ljavax/swing/JLabel;Ljava/awt/FontMetrics;Ljava/lang/String;Ljavax/swing/Icon;Ljava/awt/Rectangle;Ljava/awt/Rectangle;Ljava/awt/Rectangle;)Ljava/lang/String;";
pub const LABEL_DRAW: &str = "(Ljavax/swing/JLabel;Ljava/awt/Graphics;Ljava/lang/String;II)V";
fn label_ui(f: &mut Definition) {
    let access = PUBLIC | NATIVE;
    f.declare_method(STATIC | NATIVE, "labelInputMap", MAP_FN);
    f.declare_method(STATIC | NATIVE, "labelActionMap", LABEL_ARG);
    for key in [
        "installDefaults",
        "installListeners",
        "uninstallDefaults",
        "uninstallComponents",
        "uninstallListeners",
        "installKeyboardActions",
        "uninstallKeyboardActions",
    ] {
        f.declare_method(PROTECTED | NATIVE, key, "(Ljavax/swing/JLabel;)V");
    }
    f.interfaces
        .push("java/beans/PropertyChangeListener".into());
    f.declare_method(
        access,
        "propertyChange",
        "(Ljava/beans/PropertyChangeEvent;)V",
    );
    f.declare_method(access, "uninstallUI", "(Ljavax/swing/JComponent;)V");
    f.declare_method(PROTECTED | NATIVE, "layoutCL", LABEL_LAYOUT);
    for name in ["paintEnabledText", "paintDisabledText"] {
        f.declare_method(PROTECTED | NATIVE, name, LABEL_DRAW);
    }
    for name in ["getPreferredSize", "getMaximumSize", "getMinimumSize"] {
        f.declare_method(
            access,
            name,
            "(Ljavax/swing/JComponent;)Ljava/awt/Dimension;",
        );
    }
    f.declare_method(
        access,
        "paint",
        "(Ljava/awt/Graphics;Ljavax/swing/JComponent;)V",
    );
    f.declare_method(access, "getBaseline", "(Ljavax/swing/JComponent;II)I");
    f.declare_method(
        access,
        "getBaselineResizeBehavior",
        "(Ljavax/swing/JComponent;)Ljava/awt/Component$BaselineResizeBehavior;",
    );
}

pub const LABEL_ACTION: &str = "javax/swing/plaf/basic/BasicLabelUI$Actions";
pub const MAP_FN: &str = "(Ljavax/swing/JLabel;IZ)Ljavax/swing/InputMap;";
pub const LABEL_ARG: &str = "(Ljavax/swing/JLabel;)V";
pub(super) fn label_action(f: &mut Definition) {
    f.access = 0x20;
    f.super_class = Some(super::action::ACTION.into());
    f.declare_field(PRIVATE, "operation", "I");
    f.declare_method(NATIVE, "<init>", "(Ljava/lang/String;I)V");
    f.declare_method(
        PUBLIC | NATIVE,
        "actionPerformed",
        "(Ljava/awt/event/ActionEvent;)V",
    );
}

pub const DISABLED_ICON: &str = "(Ljavax/swing/JComponent;Ljavax/swing/Icon;)Ljavax/swing/Icon;";

pub const BASIC_ITEM: &str = "javax/swing/plaf/basic/BasicMenuItemUI";
pub const MENU_DRAG: &str = "javax/swing/plaf/basic/BasicMenuItemUI$Handler";
pub const CREATE_MENU_DRAG: &str =
    "(Ljavax/swing/JComponent;)Ljavax/swing/event/MenuDragMouseListener;";
pub const DRAG_INIT: &str = "(Ljavax/swing/plaf/basic/BasicMenuItemUI;Ljavax/swing/JMenuItem;)V";
