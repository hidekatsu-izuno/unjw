//! Text attribute keys have identity and implement specific marker interfaces.
use super::*;
pub const ATTR: &str = "javax/swing/text/AttributeSet";
pub const MUT: &str = "javax/swing/text/MutableAttributeSet";
pub const SIMPLE: &str = "javax/swing/text/SimpleAttributeSet";
pub const EMPTY_SET: &str = "javax/swing/text/SimpleAttributeSet$EmptyAttributeSet";
pub const STYLE: &str = "javax/swing/text/StyleConstants";
pub const CHARACTER: &str = "javax/swing/text/StyleConstants$CharacterConstants";
pub const FONT: &str = "javax/swing/text/StyleConstants$FontConstants";
pub const COLOR: &str = "javax/swing/text/StyleConstants$ColorConstants";
pub const PARA: &str = "javax/swing/text/StyleConstants$ParagraphConstants";
pub const VALUE: &str = "Ljava/lang/Object;";
pub const SET: &str = "Ljavax/swing/text/AttributeSet;";
pub const STORE: &str = "Ljava/util/LinkedHashMap;";
pub const GET: &str = "(Ljava/lang/Object;)Ljava/lang/Object;";
pub const ADD: &str = "(Ljava/lang/Object;Ljava/lang/Object;)V";
pub const ALL: &str = "(Ljavax/swing/text/AttributeSet;)V";
pub const HAS: &str = "(Ljavax/swing/text/AttributeSet;)Z";
pub const NAMES: &str = "()Ljava/util/Enumeration;";
pub const PARENT: &str = "()Ljavax/swing/text/AttributeSet;";
pub const BOOL: &str = "(Ljava/lang/Object;)Z";
pub const CONTAINS: &str = "(Ljava/lang/Object;Ljava/lang/Object;)Z";
pub const COMPONENT: &str = "Ljava/awt/Component;";
pub const ICON: &str = "Ljavax/swing/Icon;";
pub const PAINT: &str = "Ljava/awt/Color;";
pub const STR: &str = "Ljava/lang/String;";
pub const KEYS: &[(&str, &str, &str, &str)] = &[
    ("NameAttribute", "name", STYLE, ""),
    ("ResolveAttribute", "resolver", STYLE, ""),
    ("ModelAttribute", "model", STYLE, ""),
    ("BidiLevel", "bidiLevel", CHARACTER, "I"),
    ("FontFamily", "family", FONT, STR),
    ("FontSize", "size", FONT, "I"),
    ("Bold", "bold", FONT, "Z"),
    ("Italic", "italic", FONT, "Z"),
    ("Underline", "underline", CHARACTER, "Z"),
    ("StrikeThrough", "strikethrough", CHARACTER, "Z"),
    ("Superscript", "superscript", CHARACTER, "Z"),
    ("Subscript", "subscript", CHARACTER, "Z"),
    ("Foreground", "foreground", COLOR, PAINT),
    ("Background", "background", COLOR, PAINT),
    ("ComponentAttribute", "component", CHARACTER, COMPONENT),
    ("IconAttribute", "icon", CHARACTER, ICON),
    ("ComposedTextAttribute", "composed text", STYLE, ""),
    ("FirstLineIndent", "FirstLineIndent", PARA, "F"),
    ("LeftIndent", "LeftIndent", PARA, "F"),
    ("RightIndent", "RightIndent", PARA, "F"),
    ("LineSpacing", "LineSpacing", PARA, "F"),
    ("SpaceAbove", "SpaceAbove", PARA, "F"),
    ("SpaceBelow", "SpaceBelow", PARA, "F"),
    ("Alignment", "Alignment", PARA, "I"),
    ("TabSet", "TabSet", PARA, "Ljavax/swing/text/TabSet;"),
    ("Orientation", "Orientation", PARA, ""),
];
pub fn binding(name: &str) -> bool {
    if name == ATTR {
        return true;
    }
    matches!(
        name,
        SIMPLE | EMPTY_SET | STYLE | CHARACTER | FONT | COLOR | PARA
    )
}
pub(super) fn declare(f: &mut Definition, name: &str) {
    if name == ATTR {
        text::declare(f, name);
        return;
    }
    let a = PUBLIC | NATIVE;
    let constant = PUBLIC | STATIC | FINAL;
    if name == STYLE {
        f.declare_field(PRIVATE, "representation", STR);
        f.declare_method(a, "toString", "()Ljava/lang/String;");
        f.declare_method(STATIC | NATIVE, "<clinit>", "()V");
        for &(key, _, _, kind) in KEYS {
            f.declare_field(constant, key, VALUE);
            if kind.is_empty() {
                continue;
            }
            let suffix = key.trim_end_matches("Attribute");
            let prefix = if kind == "Z" { "is" } else { "get" };
            f.declare_method(
                a | STATIC,
                &format!("{prefix}{suffix}"),
                &format!("({SET}){kind}"),
            );
            f.declare_method(
                a | STATIC,
                &format!("set{suffix}"),
                &format!("(L{MUT};{kind})V"),
            );
        }
        for alias in ["Family", "Size"] {
            f.declare_field(constant, alias, VALUE);
        }
        for (i, key) in [
            "ALIGN_LEFT",
            "ALIGN_CENTER",
            "ALIGN_RIGHT",
            "ALIGN_JUSTIFIED",
        ]
        .into_iter()
        .enumerate()
        {
            let id = f.literal(Literal::Integer(i as i32));
            f.declare_field(constant, key, "I");
            f.fields.last_mut().unwrap().constant = Some(id);
        }
        string_constant(f, constant, "ComponentElementName", "component");
        string_constant(f, constant, "IconElementName", "icon");
    } else if matches!(name, CHARACTER | FONT | COLOR | PARA) {
        f.access |= FINAL;
        f.super_class = Some(STYLE.into());
        let marker = match name {
            FONT => "Font",
            COLOR => "Color",
            PARA => "Paragraph",
            _ => "Character",
        };
        f.interfaces.push(format!("{ATTR}${marker}Attribute"));
        if matches!(name, FONT | COLOR) {
            f.interfaces.push(format!("{ATTR}$CharacterAttribute"));
        }
    } else {
        let empty = name == EMPTY_SET;
        f.interfaces.push("java/io/Serializable".into());
        if empty {
            f.access = 0;
            f.interfaces.push(ATTR.into());
        } else {
            f.interfaces
                .extend([MUT, "java/lang/Cloneable"].map(String::from));
            f.declare_field(constant, "EMPTY", SET);
            f.declare_field(PRIVATE | TRANSIENT, "table", STORE);
            f.declare_method(STATIC | NATIVE, "<clinit>", "()V");
            for (k, d) in [
                ("<init>", ALL),
                ("isEmpty", "()Z"),
                ("addAttribute", ADD),
                ("addAttributes", ALL),
                ("removeAttribute", "(Ljava/lang/Object;)V"),
                ("removeAttributes", ALL),
                ("removeAttributes", "(Ljava/util/Enumeration;)V"),
                ("setResolveParent", ALL),
                ("clone", "()Ljava/lang/Object;"),
                ("toString", "()Ljava/lang/String;"),
            ] {
                f.declare_method(a, k, d);
            }
        }
        for (k, d) in [
            ("<init>", "()V"),
            ("getAttributeCount", "()I"),
            ("isDefined", BOOL),
            ("isEqual", HAS),
            ("copyAttributes", PARENT),
            ("getAttribute", GET),
            ("getAttributeNames", NAMES),
            ("containsAttribute", CONTAINS),
            ("containsAttributes", HAS),
            ("getResolveParent", PARENT),
            ("equals", BOOL),
            ("hashCode", "()I"),
        ] {
            f.declare_method(a, k, d);
        }
    }
}
