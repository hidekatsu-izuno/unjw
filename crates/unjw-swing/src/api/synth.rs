//! Synth context, region, and style contracts shared by UI delegates.
use super::*;
pub mod default_style;
pub mod graphics;
pub mod image;
pub use text_views::themes::{CONTEXT, PAINT_BOUNDARY};
pub const ORIENT: &str = "(Ljavax/swing/plaf/synth/SynthContext;Ljava/awt/Graphics;IIIII)V";
pub const TAB: &str = "(Ljavax/swing/plaf/synth/SynthContext;Ljava/awt/Graphics;IIIIII)V";
pub const COLOR: &str = "javax/swing/plaf/synth/ColorType";
pub const REGION: &str = "javax/swing/plaf/synth/Region";
pub const STYLE: &str = "javax/swing/plaf/synth/SynthStyle";
pub const DEFAULT: &str = "javax/swing/internal/plaf/synth/DefaultSynthStyle";
pub const PAINTER: &str = "javax/swing/plaf/synth/SynthPainter";
pub const GRAPHICS: &str = "javax/swing/plaf/synth/SynthGraphicsUtils";
pub const FACTORY: &str = "javax/swing/plaf/synth/SynthStyleFactory";
pub const REGION_REF: &str = "Ljavax/swing/plaf/synth/Region;";
pub const COLOR_REF: &str = "Ljavax/swing/plaf/synth/ColorType;";
pub const STYLE_REF: &str = "Ljavax/swing/plaf/synth/SynthStyle;";
pub const CTOR: &str = "(Ljavax/swing/JComponent;Ljavax/swing/plaf/synth/Region;Ljavax/swing/plaf/synth/SynthStyle;I)V";
pub const REGION_CTOR: &str = "(Ljava/lang/String;Ljava/lang/String;Z)V";
pub const COLOR_CTOR: &str = "(Ljava/lang/String;)V";
pub const GET_STYLE: &str = "()Ljavax/swing/plaf/synth/SynthStyle;";
pub const STYLE_FOR: &str =
    "(Ljavax/swing/JComponent;Ljavax/swing/plaf/synth/Region;)Ljavax/swing/plaf/synth/SynthStyle;";
pub const REGION_FOR: &str = "(Ljavax/swing/JComponent;)Ljavax/swing/plaf/synth/Region;";
pub const GET_PAINTER: &str =
    "(Ljavax/swing/plaf/synth/SynthContext;)Ljavax/swing/plaf/synth/SynthPainter;";
pub const GET_COMPONENT: &str = "()Ljavax/swing/JComponent;";
pub const GET_FONT: &str = "(Ljavax/swing/plaf/synth/SynthContext;)Ljava/awt/Font;";
pub const GET_COLOR: &str =
    "(Ljavax/swing/plaf/synth/SynthContext;Ljavax/swing/plaf/synth/ColorType;)Ljava/awt/Color;";
pub const READ: &str =
    "(Ljavax/swing/plaf/synth/SynthContext;Ljava/lang/Object;)Ljava/lang/Object;";
pub const MAP: &str = "Ljava/util/HashMap;";
pub const COMPONENT: &str = "Ljavax/swing/JComponent;";
pub const STR: &str = "Ljava/lang/String;";
pub const COLORS: &[(&str, &str)] = &[
    ("FOREGROUND", "Foreground"),
    ("BACKGROUND", "Background"),
    ("TEXT_FOREGROUND", "TextForeground"),
    ("TEXT_BACKGROUND", "TextBackground"),
    ("FOCUS", "Focus"),
];
pub const REGIONS: &[(&str, &str)] = &[
    ("ARROW_BUTTON", "ArrowButton"),
    ("BUTTON", "Button"),
    ("CHECK_BOX", "CheckBox"),
    ("CHECK_BOX_MENU_ITEM", "CheckBoxMenuItem"),
    ("COLOR_CHOOSER", "ColorChooser"),
    ("COMBO_BOX", "ComboBox"),
    ("DESKTOP_PANE", "DesktopPane"),
    ("DESKTOP_ICON", "DesktopIcon"),
    ("EDITOR_PANE", "EditorPane"),
    ("FILE_CHOOSER", "FileChooser"),
    ("FORMATTED_TEXT_FIELD", "FormattedTextField"),
    ("INTERNAL_FRAME", "InternalFrame"),
    ("INTERNAL_FRAME_TITLE_PANE", "InternalFrameTitlePane"),
    ("LABEL", "Label"),
    ("LIST", "List"),
    ("MENU", "Menu"),
    ("MENU_BAR", "MenuBar"),
    ("MENU_ITEM", "MenuItem"),
    ("MENU_ITEM_ACCELERATOR", "MenuItemAccelerator"),
    ("OPTION_PANE", "OptionPane"),
    ("PANEL", "Panel"),
    ("PASSWORD_FIELD", "PasswordField"),
    ("POPUP_MENU", "PopupMenu"),
    ("POPUP_MENU_SEPARATOR", "PopupMenuSeparator"),
    ("PROGRESS_BAR", "ProgressBar"),
    ("RADIO_BUTTON", "RadioButton"),
    ("RADIO_BUTTON_MENU_ITEM", "RadioButtonMenuItem"),
    ("ROOT_PANE", "RootPane"),
    ("SCROLL_BAR", "ScrollBar"),
    ("SCROLL_BAR_TRACK", "ScrollBarTrack"),
    ("SCROLL_BAR_THUMB", "ScrollBarThumb"),
    ("SCROLL_PANE", "ScrollPane"),
    ("SEPARATOR", "Separator"),
    ("SLIDER", "Slider"),
    ("SLIDER_TRACK", "SliderTrack"),
    ("SLIDER_THUMB", "SliderThumb"),
    ("SPINNER", "Spinner"),
    ("SPLIT_PANE", "SplitPane"),
    ("SPLIT_PANE_DIVIDER", "SplitPaneDivider"),
    ("TABBED_PANE", "TabbedPane"),
    ("TABBED_PANE_TAB", "TabbedPaneTab"),
    ("TABBED_PANE_TAB_AREA", "TabbedPaneTabArea"),
    ("TABBED_PANE_CONTENT", "TabbedPaneContent"),
    ("TABLE", "Table"),
    ("TABLE_HEADER", "TableHeader"),
    ("TEXT_AREA", "TextArea"),
    ("TEXT_FIELD", "TextField"),
    ("TEXT_PANE", "TextPane"),
    ("TOGGLE_BUTTON", "ToggleButton"),
    ("TOOL_BAR", "ToolBar"),
    ("TOOL_BAR_CONTENT", "ToolBarContent"),
    ("TOOL_BAR_DRAG_WINDOW", "ToolBarDragWindow"),
    ("TOOL_TIP", "ToolTip"),
    ("TOOL_BAR_SEPARATOR", "ToolBarSeparator"),
    ("TREE", "Tree"),
    ("TREE_CELL", "TreeCell"),
    ("VIEWPORT", "Viewport"),
];
pub fn binding(n: &str) -> bool {
    matches!(
        n,
        CONTEXT
            | default_style::ASSOC
            | default_style::INFO
            | LOADED
            | STYLE
            | DEFAULT
            | PAINTER
            | REGION
            | COLOR
            | GRAPHICS
            | image::IMAGE
            | image::LAZY
            | image::DELEGATE
            | graphics::WRAPPER
            | FACTORY
    )
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    let p = PROTECTED | NATIVE;
    match n {
        image::IMAGE | image::LAZY | image::DELEGATE => image::declare(f, n),
        default_style::ASSOC | default_style::INFO => default_style::declare(f, n),
        REGION | COLOR => {
            let region = n == REGION;
            for &(key, _) in if region { REGIONS } else { COLORS } {
                f.declare_field(
                    PUBLIC | STATIC | FINAL,
                    key,
                    if region { REGION_REF } else { COLOR_REF },
                );
            }
            f.declare_field(PRIVATE | FINAL, "name", STR);
            f.declare_method(STATIC | NATIVE, "<clinit>", "()V");
            f.declare_method(p, "<init>", if region { REGION_CTOR } else { COLOR_CTOR });
            f.declare_method(a, "toString", "()Ljava/lang/String;");
            if region {
                f.declare_field(PRIVATE | STATIC, "regions", MAP);
                f.declare_method(NATIVE | STATIC, "getRegion", REGION_FOR);
                f.declare_field(PRIVATE | FINAL, "subregion", "Z");
                f.declare_method(a, "isSubregion", "()Z");
                f.declare_method(a, "getName", "()Ljava/lang/String;");
            } else {
                f.declare_field(PRIVATE | STATIC, "count", "I");
                f.declare_field(PUBLIC | STATIC | FINAL, "MAX_COUNT", "I");
                f.declare_field(PRIVATE | FINAL, "id", "I");
                f.declare_method(a | FINAL, "getID", "()I");
            }
        }
        CONTEXT => {
            f.declare_method(a, "<init>", CTOR);
            for (field, key, d) in [
                ("component", "getComponent", COMPONENT),
                ("region", "getRegion", REGION_REF),
                ("style", "getStyle", STYLE_REF),
                ("state", "getComponentState", "I"),
            ] {
                f.declare_field(PRIVATE, field, d);
                f.declare_method(a, key, &format!("(){d}"));
            }
        }
        PAINTER => {
            f.access |= ABSTRACT;
            f.declare_method(p, "<init>", "()V");
            for &(_, part) in REGIONS {
                if matches!(
                    part,
                    "PopupMenuSeparator" | "ToolBarSeparator" | "MenuItemAccelerator"
                ) {
                    continue;
                }
                for suffix in ["Background", "Border"] {
                    if part == "SplitPaneDivider" && suffix == "Border" {
                        continue;
                    }
                    let key = format!("paint{part}{suffix}");
                    match part {
                        "ScrollBarThumb" | "SliderThumb" => f.declare_method(a, &key, ORIENT),
                        "TabbedPaneTab" => {
                            f.declare_method(a, &key, ORIENT);
                            f.declare_method(a, &key, TAB);
                        }
                        "ProgressBar" | "ScrollBar" | "ScrollBarTrack" | "Separator" | "Slider"
                        | "SliderTrack" | "SplitPaneDivider" | "TabbedPaneTabArea" | "ToolBar"
                        | "ToolBarContent" | "ToolBarDragWindow" => {
                            f.declare_method(a, &key, PAINT_BOUNDARY);
                            f.declare_method(a, &key, ORIENT);
                        }
                        _ => f.declare_method(a, &key, PAINT_BOUNDARY),
                    }
                }
            }
            for key in [
                "paintArrowButtonForeground",
                "paintProgressBarForeground",
                "paintSeparatorForeground",
                "paintSplitPaneDividerForeground",
                "paintSplitPaneDragDivider",
            ] {
                f.declare_method(a, key, ORIENT);
            }
            f.declare_method(a, "paintTreeCellFocus", PAINT_BOUNDARY);
        }
        LOADED => {
            f.access &= !PUBLIC;
            f.super_class = Some(FACTORY.into());
            f.declare_field(PRIVATE, "xml", "[C");
            f.declare_field(PRIVATE, "resourceBase", image::CLASS);
            f.declare_method(NATIVE, "<init>", XML);
            f.declare_method(a, "getStyle", STYLE_FOR);
        }
        FACTORY => {
            f.access |= ABSTRACT;
            f.declare_method(a, "<init>", "()V");
            f.declare_method(PUBLIC | ABSTRACT, "getStyle", STYLE_FOR);
        }
        GRAPHICS | graphics::WRAPPER => graphics::declare(f, n),
        STYLE | DEFAULT => {
            f.declare_method(a, "<init>", "()V");
            if n == STYLE {
                f.access |= ABSTRACT;
                for (k, d) in [
                    ("getColor", GET_COLOR),
                    ("getFont", GET_FONT),
                    ("getPainter", GET_PAINTER),
                    ("get", READ),
                    (
                        "getGraphicsUtils",
                        "(Ljavax/swing/plaf/synth/SynthContext;)Ljavax/swing/plaf/synth/SynthGraphicsUtils;",
                    ),
                    ("isOpaque", "(Ljavax/swing/plaf/synth/SynthContext;)Z"),
                    (
                        "getInsets",
                        "(Ljavax/swing/plaf/synth/SynthContext;Ljava/awt/Insets;)Ljava/awt/Insets;",
                    ),
                    (
                        "installDefaults",
                        "(Ljavax/swing/plaf/synth/SynthContext;)V",
                    ),
                    (
                        "uninstallDefaults",
                        "(Ljavax/swing/plaf/synth/SynthContext;)V",
                    ),
                    (
                        "getInt",
                        "(Ljavax/swing/plaf/synth/SynthContext;Ljava/lang/Object;I)I",
                    ),
                    (
                        "getBoolean",
                        "(Ljavax/swing/plaf/synth/SynthContext;Ljava/lang/Object;Z)Z",
                    ),
                    (
                        "getString",
                        "(Ljavax/swing/plaf/synth/SynthContext;Ljava/lang/Object;Ljava/lang/String;)Ljava/lang/String;",
                    ),
                    (
                        "getIcon",
                        "(Ljavax/swing/plaf/synth/SynthContext;Ljava/lang/Object;)Ljavax/swing/Icon;",
                    ),
                ] {
                    f.declare_method(a, k, d);
                }
            } else {
                f.super_class = Some(STYLE.into());
                default_style::declare(f, n);
                f.declare_method(a, "<init>", XML);
                f.declare_method(a, "getPainter", GET_PAINTER);
                f.declare_field(PRIVATE, "xml", "[C");
                f.declare_field(PRIVATE, "resourceBase", image::CLASS);
                f.declare_method(PRIVATE | STATIC | NATIVE, "synthValue", EMIT);
                f.declare_method(a, "get", READ);
                f.declare_method(a, "isOpaque", "(Ljavax/swing/plaf/synth/SynthContext;)Z");
                f.declare_method(
                    a,
                    "getInsets",
                    "(Ljavax/swing/plaf/synth/SynthContext;Ljava/awt/Insets;)Ljava/awt/Insets;",
                );
            }
            for (k, d) in [
                ("getColorForState", GET_COLOR),
                ("getFontForState", GET_FONT),
            ] {
                f.declare_method(if n == STYLE { PROTECTED | ABSTRACT } else { p }, k, d);
            }
        }
        _ => unreachable!(),
    }
}
pub const LOADED: &str = "javax/swing/plaf/synth/DefaultSynthStyleFactory";
pub const XML: &str = "([CLjava/lang/Class;)V";
pub const EMIT: &str = "(I[CIIIILjavax/swing/UIDefaults;Ljava/lang/Object;)Ljava/lang/Object;";
pub const UPDATE: &str = "(Ljava/awt/Component;)V";
pub const FACTORY_REF: &str = "Ljavax/swing/plaf/synth/SynthStyleFactory;";
pub fn handles(n: &str, k: &str) -> bool {
    binding(n)
        || n == laf::SYNTH
            && matches!(
                k,
                "getRegion"
                    | "getStyle"
                    | "getStyleFactory"
                    | "setStyleFactory"
                    | "updateStyles"
                    | "createUI"
                    | "initialize"
                    | "uninitialize"
                    | "getDefaults"
                    | "load"
                    | "synthValue"
                    | "shouldUpdateStyleOnAncestorChanged"
                    | "shouldUpdateStyleOnEvent"
            )
}
pub(super) fn extend_laf(f: &mut Definition) {
    f.declare_field(PRIVATE, "xml", "[C");
    f.declare_field(PRIVATE, "resourceBase", image::CLASS);
    f.declare_method(PRIVATE | STATIC | NATIVE, "synthValue", EMIT);
    f.declare_method(PUBLIC | STATIC | NATIVE, "createUI", laf::GET_UI);
    f.declare_method(PUBLIC | STATIC | NATIVE, "updateStyles", UPDATE);
    f.declare_method(PUBLIC | NATIVE, "initialize", "()V");
    f.declare_method(PUBLIC | NATIVE, "uninitialize", "()V");
    f.declare_method(PUBLIC | NATIVE, "getDefaults", laf::GET_DEFAULTS);
    f.declare_method(
        PUBLIC | NATIVE,
        "load",
        "(Ljava/io/InputStream;Ljava/lang/Class;)V",
    );
    f.declare_method(PUBLIC | NATIVE, "shouldUpdateStyleOnAncestorChanged", "()Z");
    f.declare_method(
        PROTECTED | NATIVE,
        "shouldUpdateStyleOnEvent",
        "(Ljava/beans/PropertyChangeEvent;)Z",
    );
    f.declare_field(PRIVATE | STATIC, "styleFactory", FACTORY_REF);
    f.declare_field(PRIVATE | STATIC, "fallbackStyle", STYLE_REF);
    for (k, d) in [
        ("getRegion", REGION_FOR),
        ("getStyle", STYLE_FOR),
        (
            "getStyleFactory",
            "()Ljavax/swing/plaf/synth/SynthStyleFactory;",
        ),
        (
            "setStyleFactory",
            "(Ljavax/swing/plaf/synth/SynthStyleFactory;)V",
        ),
    ] {
        f.declare_method(PUBLIC | NATIVE | STATIC, k, d);
    }
}
