//! Formatter lifecycle and the supporting actions and document listeners.
use super::*;
pub const COMMIT: &str = "javax/swing/JFormattedTextField$CommitAction";
pub const CANCEL: &str = "javax/swing/JFormattedTextField$CancelAction";
pub const STEP: &str = "javax/swing/text/InternationalFormatter$IncrementAction";
pub const HANDLER: &str = "javax/swing/JFormattedTextField$DocumentHandler";
pub const FILTER: &str = "javax/swing/text/DefaultFormatter$DefaultDocumentFilter";
pub const NAV: &str = "javax/swing/text/DefaultFormatter$DefaultNavigationFilter";
pub const DOC_HANDLER: &str = "Ljavax/swing/JFormattedTextField$DocumentHandler;";
pub const STEP_INIT: &str = "(Ljavax/swing/text/InternationalFormatter;Ljava/lang/String;I)V";
pub const DF: &str = "Ljavax/swing/text/DefaultFormatter;";
pub const DF_INIT: &str = "(Ljavax/swing/text/DefaultFormatter;)V";
pub const READ_FIELD: &str = "()Ljavax/swing/JFormattedTextField;";
pub const SET_ACTIONS: &str = "([Ljavax/swing/Action;)V";
pub const FIELDS: &str = "(I)[Ljava/text/Format$Field;";
pub const FIELD_ARRAY: &str = "[Ljava/text/Format$Field;";
pub const MAP: &str = "Ljavax/swing/ActionMap;";
pub fn binding(n: &str) -> bool {
    matches!(n, COMMIT | CANCEL | STEP | HANDLER | FILTER | NAV)
}
pub fn handles(n: &str, k: &str) -> bool {
    binding(n)
        || matches!(
            (n, k),
            (
                FORMATTED,
                "getActions"
                    | "invalidEdit"
                    | "processFocusEvent"
                    | "processInputMethodEvent"
                    | "setDocument"
                    | "setFormatterActions"
                    | "setEdited"
                    | "isEdited"
            ) | (
                FORMATTER,
                "getActions"
                    | "getDocumentFilter"
                    | "getNavigationFilter"
                    | "invalidEdit"
                    | "clone"
                    | "uninstall"
                    | "configureField"
            ) | (
                DEFAULT_FORMAT,
                "clone"
                    | "getDocumentFilter"
                    | "getNavigationFilter"
                    | "install"
                    | "editingField"
                    | "markEditValid"
                    | "rejectEdit"
            ) | (
                INTERNATIONAL,
                "clone" | "getActions" | "getFields" | "install"
            ) | (MASK, "install")
        )
}
pub(super) fn extend(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    let p = PROTECTED | NATIVE;
    match n {
        FORMATTED => {
            for (k, d) in [
                ("edited", "Z"),
                ("composedTextExists", "Z"),
                ("documentListener", DOC_HANDLER),
                ("textFormatterActionMap", MAP),
            ] {
                f.declare_field(PRIVATE, k, d);
            }
            f.declare_field(PRIVATE | STATIC, "defaultActions", text_actions::ARRAY);
            f.declare_method(a, "getActions", editor_kit::ACTIONS);
            f.declare_method(a, "setDocument", text::SET_DOC);
            f.declare_method(p, "invalidEdit", "()V");
            f.declare_method(p, "processFocusEvent", "(Ljava/awt/event/FocusEvent;)V");
            f.declare_method(
                p,
                "processInputMethodEvent",
                "(Ljava/awt/event/InputMethodEvent;)V",
            );
            f.declare_method(NATIVE, "setFormatterActions", SET_ACTIONS);
            f.declare_method(NATIVE, "setEdited", "(Z)V");
            f.declare_method(NATIVE, "isEdited", "()Z");
        }
        FORMATTER | DEFAULT_FORMAT | INTERNATIONAL => {
            f.declare_method(
                if n == FORMATTER { p } else { a },
                "clone",
                "()Ljava/lang/Object;",
            );
            if n != DEFAULT_FORMAT {
                f.declare_method(p, "getActions", editor_kit::ACTIONS);
            }
            if n != INTERNATIONAL {
                f.declare_method(p, "getDocumentFilter", text::filter::GET_FILTER);
                f.declare_method(p, "getNavigationFilter", caret::GET_NAV);
            }
            if n == FORMATTER {
                f.declare_method(p, "invalidEdit", "()V");
                f.declare_method(NATIVE, "configureField", "(Z)V");
            } else {
                f.declare_method(a, "install", INSTALL);
            }
            if n == DEFAULT_FORMAT {
                // Document filters and increment actions are not subclasses of
                // AbstractFormatter. Keep their access local to javax.swing.text.
                f.declare_method(FINAL | NATIVE, "editingField", READ_FIELD);
                f.declare_method(FINAL | NATIVE, "markEditValid", "(Z)V");
                f.declare_method(FINAL | NATIVE, "rejectEdit", "()V");
                f.declare_field(PRIVATE, "documentFilter", text::filter::FILTER_DESC);
                f.declare_field(PRIVATE, "navigationFilter", caret::NAV_TYPE);
            }
            if n == INTERNATIONAL {
                f.declare_method(a, "getFields", FIELDS);
            }
        }
        MASK => f.declare_method(a, "install", INSTALL),
        COMMIT | CANCEL | STEP => {
            f.super_class = Some(
                if n == COMMIT {
                    text_actions::FIELD_ACTION
                } else if n == STEP {
                    action::ACTION
                } else {
                    text_actions::TEXT_ACTION
                }
                .into(),
            );
            f.declare_method(NATIVE, "<init>", if n == STEP { STEP_INIT } else { "()V" });
            f.declare_method(a, "actionPerformed", text_actions::PERFORM);
            if n == STEP {
                f.declare_field(
                    PRIVATE,
                    "formatter",
                    "Ljavax/swing/text/InternationalFormatter;",
                );
                f.declare_field(PRIVATE, "direction", "I");
            } else {
                f.declare_method(a, "isEnabled", "()Z");
            }
        }
        HANDLER => {
            f.interfaces
                .extend([text::DOC_LISTENER.into(), "java/io/Serializable".into()]);
            f.declare_field(PRIVATE, "field", FIELD_TYPE);
            f.declare_method(NATIVE, "<init>", INSTALL);
            for k in ["insertUpdate", "removeUpdate", "changedUpdate"] {
                f.declare_method(a, k, text::CALLBACK);
            }
        }
        FILTER | NAV => {
            f.interfaces.push("java/io/Serializable".into());
            f.super_class = Some(
                if n == FILTER {
                    text::filter::FILTER
                } else {
                    caret::NAV
                }
                .into(),
            );
            f.declare_field(PRIVATE, "formatter", DF);
            f.declare_method(NATIVE, "<init>", DF_INIT);
            if n == FILTER {
                for (k, d) in [
                    ("insertString", text::INSERT_TEXT),
                    ("remove", "(II)V"),
                    ("replace", text::REPLACE),
                ] {
                    f.declare_method(a, k, &text::filter::callback(d));
                }
            }
        }
        _ => {}
    }
}
