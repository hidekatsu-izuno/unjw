//! Formatted input and application-defined formatters.
use super::*;
pub(crate) const MASK: &str = "javax/swing/text/MaskFormatter";
pub(crate) const FORMATTED: &str = "javax/swing/JFormattedTextField";
pub(crate) const FORMATTER: &str = "javax/swing/JFormattedTextField$AbstractFormatter";
pub(crate) const FACTORY: &str = "javax/swing/JFormattedTextField$AbstractFormatterFactory";
pub(crate) const DEFAULT_FACTORY: &str = "javax/swing/text/DefaultFormatterFactory";
pub(crate) const DEFAULT_FORMAT: &str = "javax/swing/text/DefaultFormatter";
pub(crate) const FORMAT_TYPE: &str = "Ljavax/swing/JFormattedTextField$AbstractFormatter;";
pub(crate) const FACTORY_TYPE: &str = "Ljavax/swing/JFormattedTextField$AbstractFormatterFactory;";
pub(crate) const FIELD_TYPE: &str = "Ljavax/swing/JFormattedTextField;";
pub(crate) const FOR_FIELD: &str =
    "(Ljavax/swing/JFormattedTextField;)Ljavax/swing/JFormattedTextField$AbstractFormatter;";
pub(crate) const GET_FORMAT: &str = "()Ljavax/swing/JFormattedTextField$AbstractFormatter;";
pub(crate) const SET_FORMAT: &str = "(Ljavax/swing/JFormattedTextField$AbstractFormatter;)V";
pub(crate) const SET_FACTORY: &str =
    "(Ljavax/swing/JFormattedTextField$AbstractFormatterFactory;)V";
pub(crate) const GET_FACTORY: &str = "()Ljavax/swing/JFormattedTextField$AbstractFormatterFactory;";
pub(crate) const INSTALL: &str = "(Ljavax/swing/JFormattedTextField;)V";
pub(crate) const PARSE: &str = "(Ljava/lang/String;)Ljava/lang/Object;";
pub(crate) const DISPLAY: &str = "(Ljava/lang/Object;)Ljava/lang/String;";
pub(crate) const FORMATS: [&str; 4] = [
    "DefaultFormatter",
    "DisplayFormatter",
    "EditFormatter",
    "NullFormatter",
];
pub(crate) fn binding(name: &str) -> bool {
    matches!(
        name,
        FORMATTED
            | FORMATTER
            | FACTORY
            | DEFAULT_FACTORY
            | DEFAULT_FORMAT
            | MASK
            | INTERNATIONAL
            | NUMERIC
            | CALENDAR_FMT
    )
}
pub(super) fn declare(f: &mut ClassFile, name: &str) -> bool {
    let a = PUBLIC | NATIVE;
    let p = PROTECTED | NATIVE;
    match name {
        INTERNATIONAL | NUMERIC | CALENDAR_FMT => international(f, name),
        MASK => {
            f.super_class = Some(DEFAULT_FORMAT.into());
            f.declare_method(a, "<init>", "()V");
            f.declare_method(a, "<init>", "(Ljava/lang/String;)V");
            f.declare_method(a, "stringToValue", PARSE);
            f.declare_method(a, "valueToString", DISPLAY);
            for (key, ty) in [
                ("Mask", "Ljava/lang/String;"),
                ("Placeholder", "Ljava/lang/String;"),
                ("ValidCharacters", "Ljava/lang/String;"),
                ("InvalidCharacters", "Ljava/lang/String;"),
                ("PlaceholderCharacter", "C"),
                ("ValueContainsLiteralCharacters", "Z"),
            ] {
                f.declare_field(PRIVATE, key, ty);
                f.declare_method(a, &format!("get{key}"), &format!("(){ty}"));
                f.declare_method(a, &format!("set{key}"), &format!("({ty})V"));
            }
        }
        FORMATTED => {
            f.super_class = Some(text::INPUT.into());
            for (key, ty) in [
                ("Value", "Ljava/lang/Object;"),
                ("FocusLostBehavior", "I"),
                ("FormatterFactory", FACTORY_TYPE),
                ("Formatter", FORMAT_TYPE),
            ] {
                f.declare_field(PRIVATE, key, ty);
                f.declare_method(a, &format!("get{key}"), &format!("(){ty}"));
                f.declare_method(
                    if key == "Formatter" { p } else { a },
                    &format!("set{key}"),
                    &format!("({ty})V"),
                );
            }
            f.declare_field(PRIVATE, "valid", "Z");
            for desc in [
                "()V",
                "(Ljava/lang/Object;)V",
                FORMAT_ARG,
                SET_FORMAT,
                SET_FACTORY,
                "(Ljavax/swing/JFormattedTextField$AbstractFormatterFactory;Ljava/lang/Object;)V",
            ] {
                f.declare_method(a, "<init>", desc);
            }
            f.declare_method(NATIVE, "setEditValid", "(Z)V");
            f.declare_method(a, "isEditValid", "()Z");
            f.declare_method(a, "commitEdit", "()V");
            f.declare_method(a, "getUIClassID", "()Ljava/lang/String;");
        }
        FACTORY => {
            f.access |= ABSTRACT;
            f.declare_method(p, "<init>", "()V");
            f.declare_method(PUBLIC | ABSTRACT, "getFormatter", FOR_FIELD);
        }
        DEFAULT_FACTORY => {
            f.super_class = Some(FACTORY.into());
            f.interfaces.push("java/io/Serializable".into());
            for i in 0..=4 {
                f.declare_method(a, "<init>", &format!("({})V", FORMAT_TYPE.repeat(i)));
            }
            for key in FORMATS {
                f.declare_field(PRIVATE, key, FORMAT_TYPE);
                f.declare_method(a, &format!("get{key}"), GET_FORMAT);
                f.declare_method(a, &format!("set{key}"), SET_FORMAT);
            }
            f.declare_method(a, "getFormatter", FOR_FIELD);
        }
        FORMATTER | DEFAULT_FORMAT => {
            let method = if name == FORMATTER {
                f.access |= ABSTRACT;
                f.interfaces.push("java/io/Serializable".into());
                f.declare_method(p, "<init>", "()V");
                f.declare_field(PRIVATE, "field", FIELD_TYPE);
                f.declare_method(a, "install", INSTALL);
                f.declare_method(a, "uninstall", "()V");
                f.declare_method(
                    p,
                    "getFormattedTextField",
                    "()Ljavax/swing/JFormattedTextField;",
                );
                f.declare_method(p, "setEditValid", "(Z)V");
                PUBLIC | ABSTRACT
            } else {
                f.super_class = Some(FORMATTER.into());
                f.interfaces.push("java/lang/Cloneable".into());
                f.declare_method(a, "<init>", "()V");
                f.declare_field(PRIVATE, "ValueClass", "Ljava/lang/Class;");
                f.declare_method(a, "getValueClass", READ_CLASS);
                f.declare_method(a, "setValueClass", CLASS_ARG);
                for key in ["AllowsInvalid", "CommitsOnValidEdit", "OverwriteMode"] {
                    f.declare_field(PRIVATE, key, "Z");
                    f.declare_method(a, &format!("get{key}"), "()Z");
                    f.declare_method(a, &format!("set{key}"), "(Z)V");
                }
                a
            };
            f.declare_method(method, "stringToValue", PARSE);
            f.declare_method(method, "valueToString", DISPLAY);
        }
        _ => return false,
    }
    true
}
pub(crate) const INTERNATIONAL: &str = "javax/swing/text/InternationalFormatter";
pub(crate) const NUMERIC: &str = "javax/swing/text/NumberFormatter";
pub(crate) const CALENDAR_FMT: &str = "javax/swing/text/DateFormatter";
pub(crate) const FORMAT: &str = "java/text/Format";
pub(crate) const FORMAT_ARG: &str = "(Ljava/text/Format;)V";
pub(crate) const NUMERIC_ARG: &str = "(Ljava/text/NumberFormat;)V";
pub(crate) const DATE_ARG: &str = "(Ljava/text/DateFormat;)V";
pub(crate) const CLASS_ARG: &str = "(Ljava/lang/Class;)V";
pub(crate) const READ_CLASS: &str = "()Ljava/lang/Class;";
pub(crate) const GET_LIMIT: &str = "()Ljava/lang/Comparable;";
pub(crate) const SET_LIMIT: &str = "(Ljava/lang/Comparable;)V";
pub(crate) const READ_FORMAT: &str = "()Ljava/text/Format;";
pub(crate) const CONVERT_VALUE: &str = "(Ljava/lang/Object;)Ljava/lang/Object;";
fn international(f: &mut ClassFile, name: &str) {
    let a = PUBLIC | NATIVE;
    f.declare_method(a, "<init>", "()V");
    if name == INTERNATIONAL {
        f.super_class = Some(DEFAULT_FORMAT.into());
        f.declare_method(a, "<init>", FORMAT_ARG);
        for (key, ty) in [
            ("Format", "Ljava/text/Format;"),
            ("Minimum", "Ljava/lang/Comparable;"),
            ("Maximum", "Ljava/lang/Comparable;"),
        ] {
            f.declare_field(PRIVATE, key, ty);
            f.declare_method(a, &format!("get{key}"), &format!("(){ty}"));
            f.declare_method(a, &format!("set{key}"), &format!("({ty})V"));
        }
        f.declare_method(a, "stringToValue", PARSE);
        f.declare_method(a, "valueToString", DISPLAY);
    } else {
        f.super_class = Some(INTERNATIONAL.into());
        f.declare_method(
            a,
            "<init>",
            if name == NUMERIC {
                NUMERIC_ARG
            } else {
                DATE_ARG
            },
        );
        f.declare_method(
            a,
            "setFormat",
            if name == NUMERIC {
                FORMAT_ARG
            } else {
                DATE_ARG
            },
        );
    }
    f.declare_method(NATIVE, "convertValue", CONVERT_VALUE);
}
