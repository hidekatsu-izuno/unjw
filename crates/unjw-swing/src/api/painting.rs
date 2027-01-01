//! Internal drawing and widget helpers shared by Swing delegates.
use super::*;
pub const UTILS: &str = "javax/swing/internal/SwingUtilities2";
pub const SECTION: &str = "javax/swing/internal/SwingUtilities2$Section";
pub const PAINT: &str = "javax/swing/internal/SwingPainting";
pub const BORDER: &str = "javax/swing/internal/SwingPainting$UnscaledBorderPainter";
pub const CALLBACK: &str = "(Ljava/awt/Component;Ljava/awt/Graphics;IID)V";
pub const DRAW: &str = "(Ljavax/swing/JComponent;Ljava/awt/Graphics;Ljava/lang/String;II)V";
pub const FRC: &str = "Ljava/awt/font/FontRenderContext;";
pub const TEXT_KEY: &str = "BASICMENUITEMUI_MAX_TEXT_OFFSET";
pub const OBJ: &str = "Ljava/lang/Object;";
pub const KEYS: [(&str, &str, &str); 4] = [
    ("LAF_STATE_KEY", OBJ, "LookAndFeel State"),
    (
        "MENU_SELECTION_MANAGER_LISTENER_KEY",
        OBJ,
        "MenuSelectionManager listener key",
    ),
    ("SKIP_CLICK_COUNT", OBJ, "skipClickCount"),
    (TEXT_KEY, menu_layout::KEY_REF, "maxTextOffset"),
];
pub fn binding(n: &str) -> bool {
    matches!(n, UTILS | PAINT | BORDER)
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE | STATIC;
    if n == BORDER {
        f.access |= INTERFACE | ABSTRACT;
        f.declare_method(PUBLIC | ABSTRACT, "paintUnscaledBorder", CALLBACK);
        return;
    }
    if n == PAINT {
        f.access |= FINAL;
        for (name, colors) in [
            ("paintIcon", 1),
            ("paintArrowIcon", 1),
            ("paintCheckIcon", 2),
            ("paintAccText", 3),
        ] {
            f.declare_method(a,name,&format!("(Ljava/awt/Graphics;Ljavax/swing/internal/MenuItemLayoutHelper;Ljavax/swing/internal/MenuItemLayoutHelper$LayoutResult;{})V","Ljava/awt/Color;".repeat(colors)));
        }
        f.declare_method(a, "applyInsets", "(Ljava/awt/Rectangle;Ljava/awt/Insets;)V");
        f.declare_method(
            a,
            "applyInsets",
            "(Ljava/awt/Rectangle;Ljava/awt/Insets;Z)V",
        );
        f.declare_method(a,"paintBorder","(Ljava/awt/Component;Ljava/awt/Graphics;IIIILjavax/swing/internal/SwingPainting$UnscaledBorderPainter;)V");
        return;
    }
    f.declare_method(PUBLIC | NATIVE, "<init>", "()V");
    f.declare_method(a, "canAccessSystemClipboard", "()Z");
    for (name, d, _) in KEYS {
        f.declare_field(
            (if name == "SKIP_CLICK_COUNT" {
                PRIVATE
            } else {
                PUBLIC
            }) | STATIC
                | FINAL,
            name,
            d,
        );
    }
    f.declare_field(PUBLIC | STATIC | FINAL, "IMPLIED_CR", "Ljava/lang/String;");
    f.declare_field(PUBLIC | STATIC | FINAL, "DEFAULT_FRC", FRC);
    f.declare_method(STATIC | NATIVE, "<clinit>", "()V");
    for (k, d) in [
        ("putAATextInfo", "(ZLjava/util/Map;)V"),
        ("isComplexLayout", "([CII)Z"),
        (
            "getLeftSideBearing",
            "(Ljavax/swing/JComponent;Ljava/awt/FontMetrics;Ljava/lang/String;)I",
        ),
        (
            "getLeftSideBearing",
            "(Ljavax/swing/JComponent;Ljava/awt/FontMetrics;C)I",
        ),
        (
            "getFontMetrics",
            "(Ljavax/swing/JComponent;Ljava/awt/Graphics;)Ljava/awt/FontMetrics;",
        ),
        (
            "getFontMetrics",
            "(Ljavax/swing/JComponent;Ljava/awt/Graphics;Ljava/awt/Font;)Ljava/awt/FontMetrics;",
        ),
        (
            "getFontMetrics",
            "(Ljavax/swing/JComponent;Ljava/awt/Font;)Ljava/awt/FontMetrics;",
        ),
        (
            "stringWidth",
            "(Ljavax/swing/JComponent;Ljava/awt/FontMetrics;Ljava/lang/String;)I",
        ),
        (
            "stringWidth",
            "(Ljavax/swing/JComponent;Ljava/awt/FontMetrics;Ljava/lang/String;Z)F",
        ),
        ("clipStringIfNecessary", basic_borders::CLIP),
        ("clipString", basic_borders::CLIP),
        ("drawString", DRAW),
        (
            "drawString",
            "(Ljavax/swing/JComponent;Ljava/awt/Graphics;Ljava/lang/String;FFZ)V",
        ),
        (
            "drawStringUnderlineCharAt",
            "(Ljavax/swing/JComponent;Ljava/awt/Graphics;Ljava/lang/String;III)V",
        ),
        (
            "drawStringUnderlineCharAt",
            "(Ljavax/swing/JComponent;Ljava/awt/Graphics;Ljava/lang/String;IFFZ)V",
        ),
        (
            "drawStringUnderlineCharAt",
            "(Ljavax/swing/JComponent;Ljava/awt/Graphics;Ljava/lang/String;IFFZZ)V",
        ),
        (
            "loc2IndexFileList",
            "(Ljavax/swing/JList;Ljava/awt/Point;)I",
        ),
        (
            "pointOutsidePrefSize",
            "(Ljavax/swing/JTable;IILjava/awt/Point;)Z",
        ),
        (
            "setLeadAnchorWithoutSelection",
            "(Ljavax/swing/ListSelectionModel;II)V",
        ),
        (
            "shouldIgnore",
            "(Ljava/awt/event/MouseEvent;Ljavax/swing/JComponent;)Z",
        ),
        ("adjustFocus", "(Ljavax/swing/JComponent;)V"),
        (
            "drawChars",
            "(Ljavax/swing/JComponent;Ljava/awt/Graphics;[CIIII)I",
        ),
        (
            "drawChars",
            "(Ljavax/swing/JComponent;Ljava/awt/Graphics;[CIIFF)F",
        ),
        (
            "drawChars",
            "(Ljavax/swing/JComponent;Ljava/awt/Graphics;[CIIFFZ)F",
        ),
        ("getFontCharWidth", "(CLjava/awt/FontMetrics;Z)F"),
        ("getFontCharsWidth", "([CIILjava/awt/FontMetrics;Z)F"),
        (
            "getFontStringWidth",
            "(Ljava/lang/String;Ljava/awt/FontMetrics;Z)F",
        ),
        (
            "drawString",
            "(Ljavax/swing/JComponent;Ljava/awt/Graphics;Ljava/text/AttributedCharacterIterator;II)F",
        ),
        (
            "drawString",
            "(Ljavax/swing/JComponent;Ljava/awt/Graphics;Ljava/text/AttributedCharacterIterator;FF)F",
        ),
        ("drawVLine", "(Ljava/awt/Graphics;III)V"),
        ("drawHLine", "(Ljava/awt/Graphics;III)V"),
        ("drawRect", "(Ljava/awt/Graphics;IIII)V"),
        (
            "getGraphics2D",
            "(Ljava/awt/Graphics;)Ljava/awt/Graphics2D;",
        ),
        (
            "getFontRenderContext",
            "(Ljava/awt/Component;)Ljava/awt/font/FontRenderContext;",
        ),
        (
            "fontMetrics",
            "(Ljava/awt/Font;Ljava/awt/font/FontRenderContext;)Ljava/awt/FontMetrics;",
        ),
        (
            "useSelectedTextColor",
            "(Ljavax/swing/text/Highlighter$Highlight;Ljavax/swing/text/JTextComponent;)Z",
        ),
        (
            "displayPropertiesToCSS",
            "(Ljava/awt/Font;Ljava/awt/Color;)Ljava/lang/String;",
        ),
        (
            "makeIcon",
            "(Ljava/lang/Class;Ljava/lang/Class;Ljava/lang/String;)Ljava/lang/Object;",
        ),
        ("clipRound", "(D)I"),
        ("getUIDefaultsInt", "(Ljava/lang/Object;)I"),
        (
            "getUIDefaultsInt",
            "(Ljava/lang/Object;Ljava/util/Locale;)I",
        ),
        ("getUIDefaultsInt", "(Ljava/lang/Object;I)I"),
        (
            "getUIDefaultsInt",
            "(Ljava/lang/Object;Ljava/util/Locale;I)I",
        ),
        (
            "compositeRequestFocus",
            "(Ljava/awt/Component;)Ljava/awt/Component;",
        ),
        ("tabbedPaneChangeFocusTo", "(Ljava/awt/Component;)Z"),
        (
            "submit",
            "(Ljava/util/concurrent/Callable;)Ljava/util/concurrent/Future;",
        ),
        (
            "submit",
            "(Ljava/lang/Runnable;Ljava/lang/Object;)Ljava/util/concurrent/Future;",
        ),
        ("setSkipClickCount", "(Ljava/awt/Component;I)V"),
        (
            "getAdjustedClickCount",
            "(Ljavax/swing/text/JTextComponent;Ljava/awt/event/MouseEvent;)I",
        ),
        (
            "liesInHorizontal",
            "(Ljava/awt/Rectangle;Ljava/awt/Point;ZZ)Ljavax/swing/internal/SwingUtilities2$Section;",
        ),
        (
            "liesInVertical",
            "(Ljava/awt/Rectangle;Ljava/awt/Point;Z)Ljavax/swing/internal/SwingUtilities2$Section;",
        ),
        (
            "convertColumnIndexToModel",
            "(Ljavax/swing/table/TableColumnModel;I)I",
        ),
        (
            "convertColumnIndexToView",
            "(Ljavax/swing/table/TableColumnModel;I)I",
        ),
        ("setAltGraphMask", "(I)I"),
        ("getSystemMnemonicKeyMask", "()I"),
        (
            "getTreePath",
            "(Ljavax/swing/event/TreeModelEvent;Ljavax/swing/tree/TreeModel;)Ljavax/swing/tree/TreePath;",
        ),
        ("isScaledGraphics", "(Ljava/awt/Graphics;)Z"),
        (
            "getAndSetAntialisingHintForScaledGraphics",
            "(Ljava/awt/Graphics;)Ljava/lang/Object;",
        ),
        (
            "setAntialiasingHintForScaledGraphics",
            "(Ljava/awt/Graphics;Ljava/lang/Object;)V",
        ),
        ("isFloatingPointScale", "(Ljava/awt/geom/AffineTransform;)Z"),
        (
            "getBoolean",
            "(Ljavax/swing/JComponent;Ljava/lang/String;)Z",
        ),
        ("isScaleChanged", "(Ljava/beans/PropertyChangeEvent;)Z"),
        (
            "isScaleChanged",
            "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)Z",
        ),
    ] {
        f.declare_method(a, k, d);
    }
}
