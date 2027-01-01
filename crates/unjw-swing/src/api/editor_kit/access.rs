//! Accessible text for plain editors and link navigation for HTML editors.
use super::*;
pub const BASE: &str = "javax/swing/JEditorPane$AccessibleJEditorPane";
pub const HTML: &str = "javax/swing/JEditorPane$AccessibleJEditorPaneHTML";
pub const SUPPORT: &str = "javax/swing/JEditorPane$JEditorPaneAccessibleHypertextSupport";
pub const LINK: &str = "javax/swing/JEditorPane$JEditorPaneAccessibleHypertextSupport$HTMLLink";
pub const SUPPORT_TYPE: &str = "Ljavax/swing/JEditorPane$JEditorPaneAccessibleHypertextSupport;";
pub const SUPER_LINK: &str = "javax/accessibility/AccessibleHyperlink";
pub const SUPPORT_INIT: &str =
    "(Ljavax/swing/JEditorPane$JEditorPaneAccessibleHypertextSupport;Ljavax/swing/text/Element;)V";
pub const GET_LINK: &str = "(I)Ljavax/accessibility/AccessibleHyperlink;";
pub const GET_TEXT: &str = "()Ljavax/accessibility/AccessibleText;";
pub const DOC_TYPE: &str = "Ljavax/swing/text/Document;";
pub const LIST_TYPE: &str = "Ljava/util/ArrayList;";
pub const ACTION_DESC: &str = "(I)Ljava/lang/String;";
pub const ACTION_OBJECT: &str = "(I)Ljava/lang/Object;";
pub const OWNER: &str = "Ljavax/swing/JEditorPane;";
pub const LISTEN: &str = "(Ljavax/swing/event/DocumentListener;)V";
pub fn handles(n: &str) -> bool {
    matches!(n, BASE | HTML | SUPPORT | LINK | ROOT | CHILD)
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    if matches!(n, ROOT | CHILD) {
        return html(f, n);
    }
    let a = PUBLIC | NATIVE;
    if n == PANE {
        f.declare_method(a, "getAccessibleContext", accessible::CONTEXT_GET);
        return;
    }
    f.super_class = Some(
        match n {
            BASE => accessible::ACCESS_TEXT,
            LINK => SUPER_LINK,
            _ => BASE,
        }
        .into(),
    );
    f.declare_method(
        if matches!(n, BASE | HTML) {
            PROTECTED | NATIVE
        } else {
            a
        },
        "<init>",
        if n == LINK { SUPPORT_INIT } else { INSTALL },
    );
    match n {
        BASE => {
            f.declare_field(0, "pane", OWNER);
            f.declare_method(a, "getAccessibleDescription", MIME);
            f.declare_method(
                a,
                "getAccessibleStateSet",
                "()Ljavax/accessibility/AccessibleStateSet;",
            );
        }
        HTML => {
            f.declare_field(PRIVATE, "support", SUPPORT_TYPE);
            f.declare_method(a, "getAccessibleText", GET_TEXT);
            for (k, d) in [
                ("getAccessibleChildrenCount", "()I"),
                ("getAccessibleChild", "(I)Ljavax/accessibility/Accessible;"),
                (
                    "getAccessibleAt",
                    "(Ljava/awt/Point;)Ljavax/accessibility/Accessible;",
                ),
            ] {
                f.declare_method(a, k, d);
            }
        }
        SUPPORT => {
            f.interfaces.extend([
                "javax/accessibility/AccessibleHypertext".into(),
                text::DOC_LISTENER.into(),
            ]);
            f.declare_field(0, "doc", DOC_TYPE);
            f.declare_field(0, "linksValid", "Z");
            f.declare_field(0, "hyperlinks", LIST_TYPE);
            for k in ["changedUpdate", "insertUpdate", "removeUpdate"] {
                f.declare_method(a, k, text::CALLBACK);
            }
            f.declare_method(PRIVATE | NATIVE, "buildLinkTable", "()V");
            f.declare_method(a, "getLinkCount", "()I");
            f.declare_method(a, "getLinkIndex", "(I)I");
            f.declare_method(a, "getLink", GET_LINK);
            f.declare_method(a, "getLinkText", ACTION_DESC);
        }
        LINK => {
            f.declare_field(0, "element", element_cursor::NODE);
            f.declare_field(0, "support", SUPPORT_TYPE);
            for (k, d) in [
                ("isValid", "()Z"),
                ("getAccessibleActionCount", "()I"),
                ("doAccessibleAction", "(I)Z"),
                ("getAccessibleActionAnchor", ACTION_OBJECT),
                ("getAccessibleActionDescription", ACTION_DESC),
                ("getAccessibleActionObject", ACTION_OBJECT),
                ("getStartIndex", "()I"),
                ("getEndIndex", "()I"),
            ] {
                f.declare_method(a, k, d);
            }
        }
        _ => unreachable!(),
    }
}

pub const ROOT: &str = "javax/swing/text/html/AccessibleHTML$RootHTMLAccessibleContext";
pub const CHILD: &str = "javax/swing/text/html/AccessibleHTML$HTMLAccessibleContext";
pub const CHILD_INIT: &str = "(Ljavax/swing/JEditorPane;Ljavax/swing/text/Element;I)V";
pub const CHILD_GET: &str = "(I)Ljavax/accessibility/Accessible;";
pub const HIT_TEST: &str = "(Ljava/awt/Point;)Ljavax/accessibility/Accessible;";
pub const ROLE: &str = "javax/accessibility/AccessibleRole";
pub(crate) fn kit(f: &mut Definition) {
    f.declare_field(PRIVATE, "theEditor", OWNER);
    f.declare_field(PRIVATE, "accessibleContext", icon::CONTEXT);
    f.declare_method(
        PUBLIC | NATIVE,
        "getAccessibleContext",
        accessible::CONTEXT_GET,
    );
}
fn html(f: &mut Definition, n: &str) {
    crate::api::html_component::extend(f);
    let a = PUBLIC | NATIVE;
    if n == CHILD {
        f.access |= ABSTRACT;
        f.super_class = Some("javax/accessibility/AccessibleContext".into());
    } else {
        f.super_class = Some(accessible::ACCESS_TEXT.into());
    }
    f.interfaces.push("javax/accessibility/Accessible".into());
    f.declare_field(0, "pane", OWNER);
    if n == CHILD {
        f.declare_field(0, "element", element_cursor::NODE);
        f.declare_field(0, "index", "I");
    }
    f.declare_method(
        NATIVE,
        "<init>",
        if n == ROOT { INSTALL } else { CHILD_INIT },
    );
    for (k, d) in [
        ("getAccessibleContext", accessible::CONTEXT_GET),
        ("getAccessibleRole", accessible::ROLE_GET),
        ("getAccessibleDescription", MIME),
        ("getAccessibleName", MIME),
        ("getAccessibleIndexInParent", "()I"),
        ("getAccessibleChildrenCount", "()I"),
        ("getAccessibleChild", CHILD_GET),
        ("getAccessibleAt", HIT_TEST),
        ("getAccessibleText", GET_TEXT),
    ] {
        f.declare_method(a, k, d);
    }
}
