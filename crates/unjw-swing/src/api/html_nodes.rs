//! Text runs and images exported by HTMLEditorKit to assistive technologies.
use super::*;
use editor_kit::access as a;
pub const TEXT: &str = "javax/swing/text/html/AccessibleHTML$TextElementInfo$TextAccessibleContext";
pub const ICON: &str = "javax/swing/text/html/AccessibleHTML$IconElementInfo$IconAccessibleContext";
pub const ICONS: &str = "()[Ljavax/accessibility/AccessibleIcon;";
pub fn binding(n: &str) -> bool {
    matches!(n, TEXT | ICON)
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    super::html_info::extend(f, n);
    f.super_class = Some(a::CHILD.into());
    let access = PUBLIC | NATIVE;
    f.declare_method(NATIVE, "<init>", a::CHILD_INIT);
    for (k, d) in [
        ("getAccessibleRole", accessible::ROLE_GET),
        ("getAccessibleName", editor_kit::MIME),
        ("getAccessibleDescription", editor_kit::MIME),
    ] {
        f.declare_method(access, k, d);
    }
    if n == ICON {
        f.interfaces
            .push("javax/accessibility/AccessibleIcon".into());
        for (k, d) in [
            ("getAccessibleIcon", ICONS),
            ("getAccessibleIconDescription", editor_kit::MIME),
            ("setAccessibleIconDescription", "(Ljava/lang/String;)V"),
            ("getAccessibleIconWidth", "()I"),
            ("getAccessibleIconHeight", "()I"),
        ] {
            f.declare_method(access, k, d);
        }
    } else {
        f.interfaces
            .push("javax/accessibility/AccessibleText".into());
        for (k, d) in [
            ("getAccessibleText", a::GET_TEXT),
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
            ("getSelectedText", editor_kit::MIME),
        ] {
            f.declare_method(access, k, d);
        }
    }
}
