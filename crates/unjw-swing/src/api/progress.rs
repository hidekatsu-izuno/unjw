//! Application-facing progress monitor, stream and accessible context.
use super::*;
pub const MONITOR: &str = "javax/swing/ProgressMonitor";
pub const ACCESS: &str = "javax/swing/ProgressMonitor$AccessibleProgressMonitor";
pub const STREAM: &str = "javax/swing/ProgressMonitorInputStream";
pub const FILTER: &str = "java/io/FilterInputStream";
pub const INPUT: &str = "java/io/InputStream";
pub const MON_TYPE: &str = "Ljavax/swing/ProgressMonitor;";
pub const INIT: &str = "(Ljava/awt/Component;Ljava/lang/Object;Ljava/lang/String;II)V";
pub const CONTEXT: &str = "javax/accessibility/AccessibleContext";
pub const CT: &str = "Ljavax/accessibility/AccessibleContext;";
pub const PROPERTIES: [(&str, &str, &str); 5] = [
    ("Minimum", "min", "I"),
    ("Maximum", "max", "I"),
    ("MillisToDecideToPopup", "millisToDecideToPopup", "I"),
    ("MillisToPopup", "millisToPopup", "I"),
    ("Note", "note", "Ljava/lang/String;"),
];
pub fn binding(name: &str) -> bool {
    matches!(name, MONITOR | ACCESS | STREAM)
}
pub(super) fn declare(f: &mut Definition, name: &str) {
    let a = PUBLIC | NATIVE;
    if name == STREAM {
        f.super_class = Some(FILTER.into());
        for (k, d) in [
            ("monitor", MON_TYPE),
            ("nread", "I"),
            ("size", "I"),
            ("parentComponent", "Ljava/awt/Component;"),
            ("message", "Ljava/lang/Object;"),
        ] {
            f.declare_field(PRIVATE, k, d);
        }
        for (k, d) in [
            (
                "<init>",
                "(Ljava/awt/Component;Ljava/lang/Object;Ljava/io/InputStream;)V",
            ),
            ("getProgressMonitor", "()Ljavax/swing/ProgressMonitor;"),
            ("read", "()I"),
            ("read", "([B)I"),
            ("read", "([BII)I"),
            ("skip", "(J)J"),
            ("close", "()V"),
        ] {
            f.declare_method(a, k, d);
        }
        f.declare_method(a | SYNCHRONIZED, "reset", "()V");
        f.declare_method(PRIVATE | NATIVE, "replaceMonitor", "(I)V");
    } else if name == MONITOR {
        f.interfaces.push("javax/accessibility/Accessible".into());
        f.declare_field(PROTECTED, "accessibleContext", CT);
        f.declare_field(PRIVATE, "T0", "J");
        for (property, k, d) in PROPERTIES {
            f.declare_field(PRIVATE, k, d);
            f.declare_method(a, &format!("get{property}"), &format!("(){d}"));
            f.declare_method(a, &format!("set{property}"), &format!("({d})V"));
        }
        for (k, d) in [
            ("<init>", INIT),
            ("setProgress", "(I)V"),
            ("close", "()V"),
            ("isCanceled", "()Z"),
            (
                "getAccessibleContext",
                "()Ljavax/accessibility/AccessibleContext;",
            ),
        ] {
            f.declare_method(a, k, d);
        }
    } else {
        f.super_class = Some(CONTEXT.into());
        f.interfaces.extend(
            [
                "javax/accessibility/AccessibleText",
                "javax/swing/event/ChangeListener",
                "java/beans/PropertyChangeListener",
            ]
            .map(String::from),
        );
        f.declare_field(FINAL, "this$0", MON_TYPE);
        f.declare_method(
            PROTECTED | NATIVE,
            "<init>",
            "(Ljavax/swing/ProgressMonitor;)V",
        );
        for (k, d) in [
            ("stateChanged", "(Ljavax/swing/event/ChangeEvent;)V"),
            ("propertyChange", "(Ljava/beans/PropertyChangeEvent;)V"),
            ("getAccessibleName", "()Ljava/lang/String;"),
            ("getAccessibleDescription", "()Ljava/lang/String;"),
            (
                "getAccessibleRole",
                "()Ljavax/accessibility/AccessibleRole;",
            ),
            (
                "getAccessibleStateSet",
                "()Ljavax/accessibility/AccessibleStateSet;",
            ),
            ("getAccessibleParent", "()Ljavax/accessibility/Accessible;"),
            ("getAccessibleIndexInParent", "()I"),
            ("getAccessibleChildrenCount", "()I"),
            ("getAccessibleChild", "(I)Ljavax/accessibility/Accessible;"),
            ("getLocale", "()Ljava/util/Locale;"),
            (
                "getAccessibleComponent",
                "()Ljavax/accessibility/AccessibleComponent;",
            ),
            (
                "getAccessibleText",
                "()Ljavax/accessibility/AccessibleText;",
            ),
            (
                "getAccessibleValue",
                "()Ljavax/accessibility/AccessibleValue;",
            ),
            ("getIndexAtPoint", "(Ljava/awt/Point;)I"),
            ("getCharacterBounds", "(I)Ljava/awt/Rectangle;"),
            ("getCharCount", "()I"),
            ("getCaretPosition", "()I"),
            ("getAtIndex", "(II)Ljava/lang/String;"),
            ("getAfterIndex", "(II)Ljava/lang/String;"),
            ("getBeforeIndex", "(II)Ljava/lang/String;"),
            (
                "getCharacterAttribute",
                "(I)Ljavax/swing/text/AttributeSet;",
            ),
            ("getSelectionStart", "()I"),
            ("getSelectionEnd", "()I"),
            ("getSelectedText", "()Ljava/lang/String;"),
        ] {
            f.declare_method(a, k, d);
        }
    }
}
