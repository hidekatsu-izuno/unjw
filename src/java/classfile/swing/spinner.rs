use super::*;
mod date;
pub(crate) use date::*;
pub(crate) const ABSTRACT_SPINNER: &str = "javax/swing/AbstractSpinnerModel";
pub(crate) const SPINNER_LIST: &str = "javax/swing/SpinnerListModel";
pub(crate) const REG_TYPE: &str = "Ljavax/swing/event/EventListenerList;";
pub(crate) const GET_LISTENERS: &str = "(Ljava/lang/Class;)[Ljava/util/EventListener;";
pub(crate) const LIST_TYPE: &str = "Ljava/util/List;";
pub(crate) fn binding(name: &str) -> bool {
    widget(name)
        || matches!(
            name,
            ABSTRACT_SPINNER | SPINNER_LIST | SPINNER_NUMBER | SPINNER_DATE
        )
}
pub(super) fn declare(f: &mut ClassFile, name: &str) -> bool {
    let a = PUBLIC | NATIVE;
    match name {
        _ if widget(name) => widget_api(f, name),
        SPINNER_DATE => date::declare(f),
        SPINNER_NUMBER => number(f),
        ABSTRACT_SPINNER => {
            f.access |= ABSTRACT;
            f.interfaces.extend([
                "javax/swing/SpinnerModel".into(),
                "java/io/Serializable".into(),
            ]);
            f.declare_field(PROTECTED, "listenerList", REG_TYPE);
            f.declare_field(
                PRIVATE | TRANSIENT,
                "changeEvent",
                "Ljavax/swing/event/ChangeEvent;",
            );
            for key in ["<init>", "fireStateChanged"] {
                f.declare_method(PROTECTED | NATIVE, key, "()V");
            }
            for key in ["addChangeListener", "removeChangeListener"] {
                f.declare_method(a, key, "(Ljavax/swing/event/ChangeListener;)V");
            }
            f.declare_method(
                a,
                "getChangeListeners",
                "()[Ljavax/swing/event/ChangeListener;",
            );
            f.declare_method(a, "getListeners", GET_LISTENERS);
        }
        SPINNER_LIST => {
            f.super_class = Some(ABSTRACT_SPINNER.into());
            f.declare_field(PRIVATE, "list", LIST_TYPE);
            f.declare_field(PRIVATE, "index", "I");
            for desc in ["()V", "(Ljava/util/List;)V", "([Ljava/lang/Object;)V"] {
                f.declare_method(a, "<init>", desc);
            }
            f.declare_method(a, "getList", "()Ljava/util/List;");
            f.declare_method(a, "setList", "(Ljava/util/List;)V");
            for key in ["getValue", "getNextValue", "getPreviousValue"] {
                f.declare_method(a, key, "()Ljava/lang/Object;");
            }
            f.declare_method(a, "setValue", "(Ljava/lang/Object;)V");
        }
        _ => return false,
    }
    true
}

pub(crate) const SPINNER_NUMBER: &str = "javax/swing/SpinnerNumberModel";
pub(crate) const NUMBER_INIT: &str =
    "(Ljava/lang/Number;Ljava/lang/Comparable;Ljava/lang/Comparable;Ljava/lang/Number;)V";
pub(crate) const NUMBER_FIELDS: [(&str, &str, &str); 4] = [
    ("value", "Ljava/lang/Number;", "Value"),
    ("minimum", "Ljava/lang/Comparable;", "Minimum"),
    ("maximum", "Ljava/lang/Comparable;", "Maximum"),
    ("stepSize", "Ljava/lang/Number;", "StepSize"),
];
fn number(f: &mut ClassFile) {
    f.super_class = Some(ABSTRACT_SPINNER.into());
    f.interfaces.push("java/io/Serializable".into());
    let a = PUBLIC | NATIVE;
    for desc in ["()V", "(IIII)V", "(DDDD)V", NUMBER_INIT] {
        f.declare_method(a, "<init>", desc);
    }
    for (name, ty, key) in NUMBER_FIELDS {
        f.declare_field(PRIVATE, name, ty);
        let api = if name == "value" {
            "Ljava/lang/Object;"
        } else {
            ty
        };
        f.declare_method(a, &format!("get{key}"), &format!("(){api}"));
        f.declare_method(a, &format!("set{key}"), &format!("({api})V"));
    }
    f.declare_method(a, "getNumber", "()Ljava/lang/Number;");
    for key in ["getNextValue", "getPreviousValue"] {
        f.declare_method(a, key, "()Ljava/lang/Object;");
    }
}
pub(crate) const WIDGET: &str = "javax/swing/JSpinner";
pub(crate) const MODEL_API: &str = "javax/swing/SpinnerModel";
pub(crate) const MODEL_TYPE: &str = "Ljavax/swing/SpinnerModel;";
pub(crate) const SPINNER_TYPE: &str = "Ljavax/swing/JSpinner;";
pub(crate) const WIDGET_ARG: &str = "(Ljavax/swing/JSpinner;)V";
pub(crate) const INPUT_TYPE: &str = "Ljavax/swing/JComponent;";
pub(crate) const DEFAULT_EDITOR: &str = "javax/swing/JSpinner$DefaultEditor";
pub(crate) const NUMBER_EDITOR: &str = "javax/swing/JSpinner$NumberEditor";
pub(crate) const DATE_EDITOR: &str = "javax/swing/JSpinner$DateEditor";
pub(crate) const LIST_EDITOR: &str = "javax/swing/JSpinner$ListEditor";
pub(crate) const MODEL_RELAY: &str = "javax/swing/JSpinner$ModelListener";
pub(crate) const MAKE_EDITOR: &str = "(Ljavax/swing/SpinnerModel;)Ljavax/swing/JComponent;";
pub(crate) const READ_EDITOR: &str = "()Ljavax/swing/JComponent;";
pub(crate) const WRITE_EDITOR: &str = "(Ljavax/swing/JComponent;)V";
pub(crate) const READ_MODEL: &str = "()Ljavax/swing/SpinnerModel;";
pub(crate) const READ_WIDGET: &str = "()Ljavax/swing/JSpinner;";
pub(crate) const GET_INPUT: &str = "()Ljavax/swing/JFormattedTextField;";
pub(crate) const CHANGE_DESC: &str = "(Ljavax/swing/event/ChangeListener;)V";
pub(crate) const CHANGE_EVENT: &str = "(Ljavax/swing/event/ChangeEvent;)V";
pub(crate) const RELAY_TYPE: &str = "Ljavax/swing/JSpinner$ModelListener;";
pub(crate) const EDIT_NUMBER: &str = "javax/swing/JSpinner$NumberEditorFormatter";
pub(crate) const EDIT_DATE: &str = "javax/swing/JSpinner$DateEditorFormatter";
pub(crate) const PATTERN_ARG: &str = "(Ljavax/swing/JSpinner;Ljava/lang/String;)V";
pub(crate) const EDIT_FMT_ARG: &str = "(Ljavax/swing/SpinnerModel;Ljava/text/Format;)V";
pub(crate) fn widget(name: &str) -> bool {
    matches!(
        name,
        WIDGET
            | DEFAULT_EDITOR
            | NUMBER_EDITOR
            | DATE_EDITOR
            | LIST_EDITOR
            | MODEL_RELAY
            | EDIT_NUMBER
            | EDIT_DATE
    )
}
fn widget_api(f: &mut ClassFile, name: &str) {
    let a = PUBLIC | NATIVE;
    let p = PROTECTED | NATIVE;
    match name {
        WIDGET => {
            f.super_class = Some(component::COMPONENT.into());
            f.interfaces.push("javax/accessibility/Accessible".into());
            for (key, ty) in [
                ("model", MODEL_TYPE),
                ("editor", INPUT_TYPE),
                ("custom", "Z"),
                ("relay", RELAY_TYPE),
                ("listenerList", REG_TYPE),
                ("changeEvent", "Ljavax/swing/event/ChangeEvent;"),
            ] {
                f.declare_field(PRIVATE, key, ty);
            }
            for (key, desc) in [
                ("<init>", "()V"),
                ("<init>", "(Ljavax/swing/SpinnerModel;)V"),
                ("getUI", "()Ljavax/swing/plaf/SpinnerUI;"),
                ("setUI", "(Ljavax/swing/plaf/SpinnerUI;)V"),
                ("getUIClassID", "()Ljava/lang/String;"),
                ("updateUI", "()V"),
                ("setModel", "(Ljavax/swing/SpinnerModel;)V"),
                ("getModel", READ_MODEL),
                ("getEditor", READ_EDITOR),
                ("setEditor", WRITE_EDITOR),
                ("getValue", "()Ljava/lang/Object;"),
                ("setValue", "(Ljava/lang/Object;)V"),
                ("getNextValue", "()Ljava/lang/Object;"),
                ("getPreviousValue", "()Ljava/lang/Object;"),
                ("addChangeListener", CHANGE_DESC),
                ("removeChangeListener", CHANGE_DESC),
                (
                    "getChangeListeners",
                    "()[Ljavax/swing/event/ChangeListener;",
                ),
                ("commitEdit", "()V"),
            ] {
                f.declare_method(a, key, desc)
            }
            f.declare_method(
                a | BRIDGE | SYNTHETIC,
                "getUI",
                "()Ljavax/swing/plaf/ComponentUI;",
            );
            f.declare_method(p, "createEditor", MAKE_EDITOR);
            f.declare_method(p, "fireStateChanged", "()V");
        }
        EDIT_NUMBER | EDIT_DATE => {
            f.super_class = Some(
                if name == EDIT_NUMBER {
                    formatter::NUMERIC
                } else {
                    formatter::CALENDAR_FMT
                }
                .into(),
            );
            f.declare_field(PRIVATE, "model", MODEL_TYPE);
            f.declare_method(a, "<init>", EDIT_FMT_ARG);
            if name == EDIT_NUMBER {
                f.declare_method(a, "getValueClass", formatter::READ_CLASS);
            }
            for prop in ["Minimum", "Maximum"] {
                f.declare_method(a, &format!("get{prop}"), formatter::GET_LIMIT);
                f.declare_method(a, &format!("set{prop}"), formatter::SET_LIMIT);
            }
        }
        DEFAULT_EDITOR | MODEL_RELAY => {
            f.interfaces.push("javax/swing/event/ChangeListener".into());
            if name == MODEL_RELAY {
                f.declare_field(PRIVATE, "spinner", SPINNER_TYPE);
            }
            f.declare_method(a, "<init>", WIDGET_ARG);
            f.declare_method(a, "stateChanged", CHANGE_EVENT);
            if name == DEFAULT_EDITOR {
                f.super_class = Some(component::PANEL.into());
                f.declare_field(PRIVATE, "input", formatter::FIELD_TYPE);
                f.declare_method(a, "getTextField", GET_INPUT);
                f.declare_method(a, "getSpinner", READ_WIDGET);
                f.declare_method(a, "dismiss", WIDGET_ARG);
                f.declare_method(a, "commitEdit", "()V");
            }
        }
        _ => {
            f.super_class = Some(DEFAULT_EDITOR.into());
            f.declare_method(a, "<init>", WIDGET_ARG);
            if name != LIST_EDITOR {
                f.declare_method(a, "<init>", PATTERN_ARG);
                f.declare_method(
                    a,
                    "getFormat",
                    if name == NUMBER_EDITOR {
                        "()Ljava/text/DecimalFormat;"
                    } else {
                        "()Ljava/text/SimpleDateFormat;"
                    },
                );
            }
            let model = match name {
                NUMBER_EDITOR => SPINNER_NUMBER,
                DATE_EDITOR => SPINNER_DATE,
                _ => SPINNER_LIST,
            };
            f.declare_method(a, "getModel", &format!("()L{model};"));
        }
    }
}
