//! MenuItemLayoutHelper and the carriers visible to alternative UI delegates.
use super::*;
pub const HELPER: &str = "javax/swing/internal/MenuItemLayoutHelper";
pub const FACTORY: &str = "javax/swing/internal/MenuItemCheckIconFactory";
pub const KEY: &str = "javax/swing/internal/StringUIClientPropertyKey";
pub const SIZE: &str = "javax/swing/internal/MenuItemLayoutHelper$RectSize";
pub const ALIGN: &str = "javax/swing/internal/MenuItemLayoutHelper$ColumnAlignment";
pub const RESULT: &str = "javax/swing/internal/MenuItemLayoutHelper$LayoutResult";
pub const KEY_REF: &str = "Ljavax/swing/internal/StringUIClientPropertyKey;";
pub const SIZE_REF: &str = "Ljavax/swing/internal/MenuItemLayoutHelper$RectSize;";
pub const ALIGN_REF: &str = "Ljavax/swing/internal/MenuItemLayoutHelper$ColumnAlignment;";
pub const RESULT_ARG: &str = "(Ljavax/swing/internal/MenuItemLayoutHelper$LayoutResult;)V";
pub const RESULT_GET: &str = "()Ljavax/swing/internal/MenuItemLayoutHelper$LayoutResult;";
pub const COLUMNS: &str = "()Ljavax/swing/internal/MenuItemLayoutHelper$ColumnAlignment;";
pub const MAX_WIDTH: &str =
    "(Ljavax/swing/internal/MenuItemLayoutHelper$RectSize;Ljava/lang/Object;)V";
pub const MAX_VALUE: &str = "(Ljava/lang/Object;I)I";
pub const INT_PROP: &str = "(Ljava/lang/Object;)I";
pub const ROW: &str = "(Ljavax/swing/JMenuItem;Ljavax/swing/Icon;Ljavax/swing/Icon;Ljava/awt/Rectangle;ILjava/lang/String;ZLjava/awt/Font;Ljava/awt/Font;ZLjava/lang/String;)V";
pub const RECTS: &str = "(Ljava/awt/Rectangle;Ljava/awt/Rectangle;Ljava/awt/Rectangle;Ljava/awt/Rectangle;Ljava/awt/Rectangle;Ljava/awt/Rectangle;)V";
pub const RECT: &str = "Ljava/awt/Rectangle;";
pub const FONT: &str = "Ljava/awt/Font;";
pub const FM: &str = "Ljava/awt/FontMetrics;";
pub const STR: &str = "Ljava/lang/String;";
pub const ICON: &str = "Ljavax/swing/Icon;";
pub const PARENT: &str = "(Ljavax/swing/JMenuItem;)Ljavax/swing/JComponent;";
pub const USE: &str = "(Ljavax/swing/JMenuItem;)Z";
pub const COMPAT: &str = "(Ljava/lang/Object;Ljava/lang/String;)Z";
pub const ADD: &str = "(IILjava/awt/Dimension;)V";
pub const ADD_MAX: &str =
    "(Ljavax/swing/internal/MenuItemLayoutHelper$RectSize;ILjava/awt/Dimension;)V";
pub const NAMES: [&str; 6] = ["Icon", "Text", "Acc", "Check", "Arrow", "Label"];
pub const KEYS: [&str; 6] = [
    "MAX_ICON_WIDTH",
    "MAX_TEXT_WIDTH",
    "MAX_ACC_WIDTH",
    "MAX_CHECK_WIDTH",
    "MAX_ARROW_WIDTH",
    "MAX_LABEL_WIDTH",
];
pub const DIMS: [&str; 4] = ["Width", "Height", "OrigWidth", "MaxWidth"];
pub const PARAMS: [(&str, &str); 26] = [
    ("MenuItem", menu_ui::ITEM),
    ("MenuItemParent", "Ljavax/swing/JComponent;"),
    ("Font", FONT),
    ("AccFont", FONT),
    ("FontMetrics", FM),
    ("AccFontMetrics", FM),
    ("Icon", ICON),
    ("CheckIcon", ICON),
    ("ArrowIcon", ICON),
    ("Text", STR),
    ("AccText", STR),
    ("ColumnLayout", "Z"),
    ("UseCheckAndArrow", "Z"),
    ("LeftToRight", "Z"),
    ("TopLevelMenu", "Z"),
    ("HtmlView", "Ljavax/swing/text/View;"),
    ("VerticalAlignment", "I"),
    ("HorizontalAlignment", "I"),
    ("VerticalTextPosition", "I"),
    ("HorizontalTextPosition", "I"),
    ("Gap", "I"),
    ("LeadingGap", "I"),
    ("AfterCheckIconGap", "I"),
    ("MinTextOffset", "I"),
    ("ViewRect", RECT),
    ("LeftTextExtraWidth", "I"),
];
pub fn binding(n: &str) -> bool {
    matches!(n, HELPER | KEY | FACTORY | ALIGN | RESULT | SIZE)
}
pub fn fields(n: &str) -> Vec<(String, &'static str)> {
    match n {
        SIZE => DIMS.into_iter().map(|key| (key.into(), "I")).collect(),
        ALIGN => [3, 0, 1, 2, 4]
            .into_iter()
            .map(|i| (format!("{}Alignment", NAMES[i]), "I"))
            .collect(),
        RESULT => NAMES
            .into_iter()
            .map(|s| (format!("{s}Rect"), RECT))
            .collect(),
        HELPER => PARAMS
            .into_iter()
            .map(|(k, d)| (k.into(), d))
            .chain(NAMES.into_iter().map(|s| (format!("{s}Size"), SIZE_REF)))
            .collect(),
        _ => vec![],
    }
}
pub fn property(name: &str) -> String {
    format!("{}{}", name[..1].to_ascii_lowercase(), &name[1..])
}
pub fn getter(k: &str, d: &str) -> String {
    if k == "UseCheckAndArrow" {
        "useCheckAndArrow".into()
    } else if d == "Z" {
        format!("is{k}")
    } else {
        format!("get{k}")
    }
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    let p = PROTECTED | NATIVE;
    let s = a | STATIC;
    for (key, d) in fields(n) {
        f.declare_field(PRIVATE, &property(&key), d);
        f.declare_method(a, &getter(&key, d), &format!("(){d}"));
        if n != ALIGN && key != "LeftTextExtraWidth" {
            f.declare_method(
                if n == HELPER { p } else { a },
                &format!("set{key}"),
                &format!("({d})V"),
            );
        }
    }
    match n {
        KEY => {
            f.interfaces.push("javax/swing/UIClientPropertyKey".into());
            f.declare_field(PRIVATE | FINAL, "key", STR);
            f.declare_method(a, "<init>", "(Ljava/lang/String;)V");
            f.declare_method(a, "toString", "()Ljava/lang/String;");
        }
        FACTORY => {
            f.access |= ABSTRACT | INTERFACE;
            f.declare_method(
                PUBLIC | ABSTRACT,
                "getIcon",
                "(Ljavax/swing/JMenuItem;)Ljavax/swing/Icon;",
            );
            f.declare_method(PUBLIC | ABSTRACT, "isCompatible", COMPAT);
        }
        SIZE => {
            f.declare_method(a, "<init>", "()V");
            f.declare_method(a, "<init>", "(IIII)V");
            f.declare_method(a, "toString", "()Ljava/lang/String;");
        }
        RESULT => {
            f.declare_method(a, "<init>", "()V");
            f.declare_method(a, "<init>", RECTS);
            f.declare_method(a, "getAllRects", "()Ljava/util/Map;");
        }
        ALIGN => {
            f.declare_method(a, "<init>", "(IIIII)V");
            f.declare_method(STATIC | NATIVE, "<clinit>", "()V");
            for key in ["LEFT_ALIGNMENT", "RIGHT_ALIGNMENT"] {
                f.declare_field(PUBLIC | STATIC | FINAL, key, ALIGN_REF);
            }
        }
        HELPER => {
            f.declare_method(STATIC | NATIVE, "<clinit>", "()V");
            for key in KEYS {
                f.declare_field(PUBLIC | STATIC | FINAL, key, KEY_REF);
            }
            f.declare_method(p, "<init>", "()V");
            f.declare_method(a, "<init>", ROW);
            f.declare_method(p, "reset", ROW);
            for k in ["calcWidthsAndHeights", "calcMaxWidths"] {
                f.declare_method(p, k, "()V");
            }
            f.declare_method(p, "calcMaxWidth", MAX_WIDTH);
            f.declare_method(p, "calcMaxValue", MAX_VALUE);
            f.declare_method(p, "getParentIntProperty", INT_PROP);
            f.declare_method(s, "isColumnLayout", "(ZLjavax/swing/JMenuItem;)Z");
            f.declare_method(s, "isColumnLayout", "(ZIII)Z");
            f.declare_method(a, "layoutMenuItem", RESULT_GET);
            for k in ["getLTRColumnAlignment", "getRTLColumnAlignment"] {
                f.declare_method(a, k, COLUMNS);
            }
            for k in ["prepareForLayout", "layoutIconAndTextInLabelRect"] {
                f.declare_method(p, k, RESULT_ARG);
            }
            f.declare_method(s, "getMenuItemParent", PARENT);
            f.declare_method(s, "clearUsedParentClientProperties", menu_ui::ITEM_ARG);
            f.declare_method(s, "clearUsedClientProperties", button_ui::UI_ARG);
            f.declare_method(s | VARARGS, "max", "([I)I");
            f.declare_method(s, "createMaxRect", "()Ljava/awt/Rectangle;");
            f.declare_method(s, "addMaxWidth", ADD_MAX);
            f.declare_method(s, "addWidth", ADD);
            f.declare_method(s, "useCheckAndArrow", USE);
        }
        _ => unreachable!(),
    }
}
