//! Named styles, immutable small sets and shared font lookups.
use super::*;
use attributes::{ADD, ALL, ATTR, BOOL, CONTAINS, GET, HAS, NAMES, PARENT, SET};
pub const CONTEXT: &str = "javax/swing/text/StyleContext";
pub const CONTRACT: &str = "javax/swing/text/AbstractDocument$AttributeContext";
pub const SMALL: &str = "javax/swing/text/StyleContext$SmallAttributeSet";
pub const NAMED: &str = "javax/swing/text/StyleContext$NamedStyle";
pub const STYLE_API: &str = "javax/swing/text/Style";
pub const CT: &str = "Ljavax/swing/text/StyleContext;";
pub const NT: &str = "Ljavax/swing/text/StyleContext$NamedStyle;";
pub const MAP: &str = "Ljava/util/HashMap;";
pub const NAMED_INIT: &str =
    "(Ljavax/swing/text/StyleContext;Ljava/lang/String;Ljavax/swing/text/Style;)V";
pub const INNER: &str = "(Ljavax/swing/text/StyleContext;)V";
pub const SMALL_INIT: &str = "(Ljavax/swing/text/StyleContext;Ljavax/swing/text/AttributeSet;)V";
pub const GET_STYLE: &str = "(Ljava/lang/String;)Ljavax/swing/text/Style;";
pub const ADD_STYLE: &str = "(Ljava/lang/String;Ljavax/swing/text/Style;)Ljavax/swing/text/Style;";
pub const SMALL_CREATE: &str =
    "(Ljavax/swing/text/AttributeSet;)Ljavax/swing/text/StyleContext$SmallAttributeSet;";
pub const LARGE_CREATE: &str =
    "(Ljavax/swing/text/AttributeSet;)Ljavax/swing/text/MutableAttributeSet;";
pub const FONT_GET: &str = "(Ljava/lang/String;II)Ljava/awt/Font;";
pub const SET_FONT: &str = "(Ljavax/swing/text/AttributeSet;)Ljava/awt/Font;";
pub const COLOR_GET: &str = "(Ljavax/swing/text/AttributeSet;)Ljava/awt/Color;";
pub const STRING: &str = "()Ljava/lang/String;";
pub const OPS: [(&str, &str); 5] = [
    ("addAttribute", ADD),
    ("addAttributes", ALL),
    ("removeAttribute", "(Ljava/lang/Object;)V"),
    ("removeAttributes", "(Ljava/util/Enumeration;)V"),
    ("removeAttributes", ALL),
];
pub fn edit(d: &str) -> String {
    format!("({SET}{}){SET}", &d[1..d.len() - 2])
}
pub fn binding(n: &str) -> bool {
    matches!(n, CONTEXT | CONTRACT | NAMED | SMALL)
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    if matches!(n, CONTRACT | CONTEXT) {
        let access = if n == CONTRACT {
            f.access |= ABSTRACT | INTERFACE;
            PUBLIC | ABSTRACT
        } else {
            a
        };
        for (k, d) in OPS {
            f.declare_method(
                access | if n == CONTEXT { SYNCHRONIZED } else { 0 },
                k,
                &edit(d),
            );
        }
        f.declare_method(access, "getEmptySet", PARENT);
        f.declare_method(access, "reclaim", ALL);
        if n == CONTRACT {
            return;
        }
        f.interfaces
            .extend([CONTRACT, "java/io/Serializable"].map(String::from));
        super::style_io::extend(f);
        string_constant(f, PUBLIC, "DEFAULT_STYLE", "default");
        f.declare_field(PRIVATE | STATIC, "defaultContext", CT);
        f.declare_field(PRIVATE, "styles", NT);
        for key in ["fonts", "pool"] {
            f.declare_field(PRIVATE, key, MAP);
        }
        f.declare_method(
            a | STATIC | FINAL,
            "getDefaultStyleContext",
            "()Ljavax/swing/text/StyleContext;",
        );
        for (k, d) in [
            ("<init>", "()V"),
            ("addStyle", ADD_STYLE),
            ("getStyle", GET_STYLE),
            ("removeStyle", "(Ljava/lang/String;)V"),
            ("getStyleNames", NAMES),
            ("getFont", SET_FONT),
            ("getFont", FONT_GET),
            ("getForeground", COLOR_GET),
            ("getBackground", COLOR_GET),
            ("getFontMetrics", "(Ljava/awt/Font;)Ljava/awt/FontMetrics;"),
        ] {
            f.declare_method(a, k, d);
        }
        for (k, d) in [
            ("getCompressionThreshold", "()I"),
            ("createSmallAttributeSet", SMALL_CREATE),
            ("createLargeAttributeSet", LARGE_CREATE),
        ] {
            f.declare_method(PROTECTED | NATIVE, k, d);
        }
    } else {
        f.declare_field(FINAL, "this$0", CT);
        f.declare_field(PRIVATE, "attributes", SET);
        for (k, d) in [
            ("getAttributeCount", "()I"),
            ("isDefined", BOOL),
            ("isEqual", HAS),
            ("copyAttributes", PARENT),
            ("getAttribute", GET),
            ("getAttributeNames", NAMES),
            ("containsAttribute", CONTAINS),
            ("containsAttributes", HAS),
            ("getResolveParent", PARENT),
            ("toString", STRING),
        ] {
            f.declare_method(a, k, d);
        }
        if n == SMALL {
            f.interfaces.push(ATTR.into());
            for (k, d) in [
                ("<init>", SMALL_INIT),
                (
                    "<init>",
                    "(Ljavax/swing/text/StyleContext;[Ljava/lang/Object;)V",
                ),
                ("clone", "()Ljava/lang/Object;"),
                ("hashCode", "()I"),
                ("equals", BOOL),
            ] {
                f.declare_method(a, k, d);
            }
            return;
        }
        f.interfaces
            .extend([STYLE_API, "java/io/Serializable"].map(String::from));
        for (k, d) in OPS {
            f.declare_method(a, k, d);
        }
        for (k, d) in [
            ("<init>", NAMED_INIT),
            ("<init>", INNER),
            (
                "<init>",
                "(Ljavax/swing/text/StyleContext;Ljavax/swing/text/Style;)V",
            ),
            ("getName", STRING),
            ("setName", "(Ljava/lang/String;)V"),
            ("setResolveParent", ALL),
            (
                "getListeners",
                "(Ljava/lang/Class;)[Ljava/util/EventListener;",
            ),
        ] {
            f.declare_method(a, k, d);
        }
        f.declare_field(PROTECTED, "listenerList", component_events::LISTENER_TYPE);
        f.declare_field(
            PROTECTED | TRANSIENT,
            "changeEvent",
            "Ljavax/swing/event/ChangeEvent;",
        );
        f.declare_method(PROTECTED | NATIVE, "fireStateChanged", "()V");
    }
    for k in ["addChangeListener", "removeChangeListener"] {
        f.declare_method(a, k, "(Ljavax/swing/event/ChangeListener;)V");
    }
    f.declare_method(
        a,
        "getChangeListeners",
        "()[Ljavax/swing/event/ChangeListener;",
    );
}
