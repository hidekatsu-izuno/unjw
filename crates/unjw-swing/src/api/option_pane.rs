//! JOptionPane's bound properties, standard choices, and option pane delegates.
use super::*;
pub mod events;
pub mod layout;
pub mod messages;
pub mod synth;
pub const LINE: &str = "(Ljava/awt/Container;[CII)V";
pub const BURST: &str = "(Ljava/awt/Container;Ljava/lang/String;I)V";
use crate::windows::{MessageType, OptionType};
pub const CLOSE_ACTION: &str = "javax/swing/plaf/basic/BasicOptionPaneUI$Actions";
pub const PANE: &str = "javax/swing/JOptionPane";
pub const UI: &str = "javax/swing/plaf/OptionPaneUI";
pub const BASIC: &str = "javax/swing/plaf/basic/BasicOptionPaneUI";
pub const SYNTH: &str = "javax/swing/plaf/synth/SynthOptionPaneUI";
pub const ACCESS: &str = "javax/swing/JOptionPane$AccessibleJOptionPane";
pub const BUTTON: &str = "javax/swing/plaf/basic/BasicOptionPaneUI$ButtonActionListener";
pub const OBSERVER: &str = "javax/swing/plaf/basic/BasicOptionPaneUI$PropertyChangeHandler";
pub const OWNER: &str = "Ljavax/swing/JOptionPane;";
pub const ARG: &str = "(Ljavax/swing/JOptionPane;)V";
pub const DELEGATE: &str = "Ljavax/swing/plaf/basic/BasicOptionPaneUI;";
pub const OBSERVE: &str = "(Ljavax/swing/plaf/basic/BasicOptionPaneUI;)V";
pub const CLICK: &str = "(Ljavax/swing/plaf/basic/BasicOptionPaneUI;I)V";
pub const UI_GET: &str = "()Ljavax/swing/plaf/OptionPaneUI;";
pub const UI_SET: &str = "(Ljavax/swing/plaf/OptionPaneUI;)V";
pub const OBJ: &str = "Ljava/lang/Object;";
pub const ITEMS: &str = "[Ljava/lang/Object;";
pub const ICON: &str = "Ljavax/swing/Icon;";
pub const COMP: &str = "Ljavax/swing/JComponent;";
pub const AWT_COMP: &str = "Ljava/awt/Component;";
pub const TYPE_ERROR: &str = "JOptionPane: type must be one of JOptionPane.ERROR_MESSAGE, JOptionPane.INFORMATION_MESSAGE, JOptionPane.WARNING_MESSAGE, JOptionPane.QUESTION_MESSAGE or JOptionPane.PLAIN_MESSAGE";
pub const OPTION_ERROR: &str = "JOptionPane: option type must be one of JOptionPane.DEFAULT_OPTION, JOptionPane.YES_NO_OPTION, JOptionPane.YES_NO_CANCEL_OPTION or JOptionPane.OK_CANCEL_OPTION";
pub const PROPERTIES: [(&str, &str, &str); 11] = [
    ("ICON", "icon", ICON),
    ("MESSAGE", "message", OBJ),
    ("VALUE", "value", OBJ),
    ("OPTIONS", "options", ITEMS),
    ("INITIAL_VALUE", "initialValue", OBJ),
    ("MESSAGE_TYPE", "messageType", "I"),
    ("OPTION_TYPE", "optionType", "I"),
    ("SELECTION_VALUES", "selectionValues", ITEMS),
    ("INITIAL_SELECTION_VALUE", "initialSelectionValue", OBJ),
    ("INPUT_VALUE", "inputValue", OBJ),
    ("WANTS_INPUT", "wantsInput", "Z"),
];
pub const CONSTRUCTORS: [&str; 7] = [
    "()V",
    "(Ljava/lang/Object;)V",
    "(Ljava/lang/Object;I)V",
    "(Ljava/lang/Object;II)V",
    "(Ljava/lang/Object;IILjavax/swing/Icon;)V",
    "(Ljava/lang/Object;IILjavax/swing/Icon;[Ljava/lang/Object;)V",
    "(Ljava/lang/Object;IILjavax/swing/Icon;[Ljava/lang/Object;Ljava/lang/Object;)V",
];
pub const FRAME_GET: &str = "()Ljava/awt/Frame;";
pub const DESKTOP_GET: &str = "(Ljava/awt/Component;)Ljavax/swing/JDesktopPane;";
pub const PARENT_GET: &str = "(Ljava/awt/Component;)Ljava/awt/Frame;";
pub const LISTENER: &str = "Ljava/beans/PropertyChangeListener;";
pub const SELECT: &str = "(Ljavax/swing/JOptionPane;)Z";
pub const DIM: &str = "Ljava/awt/Dimension;";
pub const CONTAINER: &str = "()Ljava/awt/Container;";
pub const ACTION: &str = "(I)Ljava/awt/event/ActionListener;";
pub const METHODS: &[(&str, &str)] = &[
    ("installDefaults", "()V"),
    ("uninstallDefaults", "()V"),
    ("installListeners", "()V"),
    ("uninstallListeners", "()V"),
    ("installComponents", "()V"),
    ("uninstallComponents", "()V"),
    ("installKeyboardActions", "()V"),
    ("uninstallKeyboardActions", "()V"),
    ("createLayoutManager", "()Ljava/awt/LayoutManager;"),
    ("createMessageArea", CONTAINER),
    ("createSeparator", CONTAINER),
    ("createButtonArea", CONTAINER),
    (
        "createPropertyChangeListener",
        "()Ljava/beans/PropertyChangeListener;",
    ),
    ("createButtonActionListener", ACTION),
    ("getMessage", "()Ljava/lang/Object;"),
    ("getIcon", "()Ljavax/swing/Icon;"),
    ("getIconForType", "(I)Ljavax/swing/Icon;"),
    ("getButtons", "()[Ljava/lang/Object;"),
    ("getInitialValueIndex", "()I"),
    ("getMaxCharactersPerLineCount", "()I"),
    ("getSizeButtonsToSameWidth", "()Z"),
    ("resetInputValue", "()V"),
    (
        "addButtonComponents",
        "(Ljava/awt/Container;[Ljava/lang/Object;I)V",
    ),
    ("addIcon", "(Ljava/awt/Container;)V"),
];
pub const CHOICES: &[(i32, &[(&str, &str)])] = &[
    (-1, &[("ok", "OK")]),
    (0, &[("yes", "Yes"), ("no", "No")]),
    (1, &[("yes", "Yes"), ("no", "No"), ("cancel", "Cancel")]),
    (2, &[("ok", "OK"), ("cancel", "Cancel")]),
];
pub fn check(message: i32, kind: i32) -> i32 {
    let max = if message != 0 {
        MessageType::Question as i32
    } else {
        OptionType::OkCancel as i32
    };
    i32::from((-1..=max).contains(&kind))
}
pub fn button(option: i32, custom: i32, index: i32) -> (i32, i32) {
    let read = custom != 0 || option == OptionType::Default as i32 || index == 0;
    let result = if custom == 0 && option == OptionType::OkCancel as i32 && index == 1 {
        2
    } else {
        index
    };
    (i32::from(read), result)
}
pub fn binding(name: &str) -> bool {
    if name == layout::TYPE || events::binding(name) {
        return true;
    }
    matches!(
        name,
        PANE | BASIC | SYNTH | ACCESS | BUTTON | OBSERVER | CLOSE_ACTION
    )
}
fn number(f: &mut Definition, name: &str, value: i32) {
    let id = f.literal(Literal::Integer(value));
    f.declare_field(PUBLIC | FINAL | STATIC, name, "I");
    f.fields.last_mut().unwrap().constant = Some(id);
}
pub fn suffix(k: &str) -> String {
    format!("{}{}", k[..1].to_uppercase(), &k[1..])
}
pub(super) fn declare(f: &mut Definition, name: &str) {
    let a = PUBLIC | NATIVE;
    match name {
        layout::TYPE => layout::declare(f),
        _ if events::binding(name) => events::declare(f, name),
        CLOSE_ACTION => {
            f.access = 0;
            f.super_class = Some(action::ACTION.into());
            f.declare_method(NATIVE, "<init>", "(Ljava/lang/String;)V");
            f.declare_method(a, "actionPerformed", button::ACTION_DESC);
        }
        BASIC | SYNTH => {
            laf::declare(f, name);
            f.declare_method(a | STATIC, "createUI", laf::GET_UI);
            if name == SYNTH {
                synth::declare(f);
                return;
            }
            f.declare_method(PROTECTED | NATIVE, "addMessageComponents", synth::APPEND);
            f.declare_method(PROTECTED | NATIVE, "burstStringInto", BURST);
            f.declare_method(PROTECTED | FINAL | NATIVE, "appendText", BURST);
            f.declare_method(NATIVE, "appendLine", LINE);
            number(f, "MinimumWidth", 262);
            number(f, "MinimumHeight", 90);
            for (k, d) in [
                ("optionPane", OWNER),
                ("inputComponent", COMP),
                ("initialFocusComponent", AWT_COMP),
                ("hasCustomComponents", "Z"),
                ("minimumSize", DIM),
                ("propertyChangeListener", LISTENER),
            ] {
                f.declare_field(PROTECTED, k, d);
            }
            for &(k, d) in METHODS {
                f.declare_method(PROTECTED | NATIVE, k, d);
            }
            for (k, d) in [
                ("installUI", "(Ljavax/swing/JComponent;)V"),
                ("uninstallUI", "(Ljavax/swing/JComponent;)V"),
                (
                    "getPreferredSize",
                    "(Ljavax/swing/JComponent;)Ljava/awt/Dimension;",
                ),
                ("getMinimumOptionPaneSize", "()Ljava/awt/Dimension;"),
                ("selectInitialValue", ARG),
                ("containsCustomComponents", SELECT),
            ] {
                f.declare_method(a, k, d);
            }
            f.declare_method(
                NATIVE,
                "appendMessage",
                "(Ljava/awt/Container;Ljava/lang/Object;)V",
            );
        }
        BUTTON | OBSERVER => {
            f.declare_field(FINAL, "this$0", DELEGATE);
            if name == BUTTON {
                f.interfaces.push(button::ACTION_LISTENER.into());
                f.declare_field(PROTECTED, "buttonIndex", "I");
                f.declare_method(a, "<init>", CLICK);
                f.declare_method(a, "actionPerformed", button::ACTION_DESC);
            } else {
                f.interfaces
                    .push("java/beans/PropertyChangeListener".into());
                f.declare_method(a, "<init>", OBSERVE);
                f.declare_method(a, "propertyChange", "(Ljava/beans/PropertyChangeEvent;)V");
            }
        }
        ACCESS => {
            f.super_class = Some(accessible::BASE_CONTEXT.into());
            f.declare_method(PROTECTED | NATIVE, "<init>", ARG);
            f.declare_method(a, "getAccessibleRole", accessible::ROLE_GET);
        }
        PANE => {
            f.super_class = Some(component::COMPONENT.into());
            f.interfaces.push("javax/accessibility/Accessible".into());
            for (k, v) in [
                ("DEFAULT_OPTION", -1),
                ("YES_NO_OPTION", 0),
                ("YES_NO_CANCEL_OPTION", 1),
                ("OK_CANCEL_OPTION", 2),
                ("YES_OPTION", 0),
                ("NO_OPTION", 1),
                ("CANCEL_OPTION", 2),
                ("OK_OPTION", 0),
                ("CLOSED_OPTION", -1),
                ("ERROR_MESSAGE", 0),
                ("INFORMATION_MESSAGE", 1),
                ("WARNING_MESSAGE", 2),
                ("QUESTION_MESSAGE", 3),
                ("PLAIN_MESSAGE", -1),
            ] {
                number(f, k, v);
            }
            f.declare_field(PUBLIC | STATIC | FINAL, "UNINITIALIZED_VALUE", OBJ);
            f.declare_field(PRIVATE | STATIC, "rootFrame", "Ljava/awt/Frame;");
            f.declare_method(STATIC | NATIVE, "<clinit>", "()V");
            for desc in CONSTRUCTORS {
                f.declare_method(a, "<init>", desc);
            }
            for (constant, k, d) in PROPERTIES {
                string_constant(f, PUBLIC, &format!("{constant}_PROPERTY"), k);
                f.declare_field(
                    if matches!(d, "I" | "Z") {
                        PROTECTED
                    } else {
                        PROTECTED | TRANSIENT
                    },
                    k,
                    d,
                );
                let s = suffix(k);
                f.declare_method(a, &format!("get{s}"), &format!("(){d}"));
                f.declare_method(a, &format!("set{s}"), &format!("({d})V"));
            }
            for (k, d) in [
                ("getUI", UI_GET),
                ("setUI", UI_SET),
                ("updateUI", "()V"),
                ("getUIClassID", laf::GET_TEXT),
                ("getAccessibleContext", accessible::CONTEXT_GET),
                ("getMaxCharactersPerLineCount", "()I"),
                ("selectInitialValue", "()V"),
                ("createDialog", "(Ljava/lang/String;)Ljavax/swing/JDialog;"),
                (
                    "createDialog",
                    "(Ljava/awt/Component;Ljava/lang/String;)Ljavax/swing/JDialog;",
                ),
                (
                    "createInternalFrame",
                    "(Ljava/awt/Component;Ljava/lang/String;)Ljavax/swing/JInternalFrame;",
                ),
            ] {
                f.declare_method(a, k, d);
            }
            f.declare_method(
                a | BRIDGE | SYNTHETIC,
                "getUI",
                "()Ljavax/swing/plaf/ComponentUI;",
            );
            f.declare_method(PROTECTED | NATIVE, "paramString", laf::GET_TEXT);
            for (k, d) in [
                ("getRootFrame", FRAME_GET),
                ("setRootFrame", "(Ljava/awt/Frame;)V"),
                ("getFrameForComponent", PARENT_GET),
                ("getDesktopPaneForComponent", DESKTOP_GET),
                ("showInputDialog", "(Ljava/lang/Object;)Ljava/lang/String;"),
                (
                    "showInputDialog",
                    "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/String;",
                ),
                (
                    "showInputDialog",
                    "(Ljava/awt/Component;Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/String;",
                ),
            ] {
                f.declare_method(a | STATIC, k, d);
            }
            let title = "Ljava/lang/String;";
            for prefix in ["show", "showInternal"] {
                for (kind, result, endings) in [
                    (
                        "Message",
                        "V",
                        &[
                            "",
                            "Ljava/lang/String;I",
                            "Ljava/lang/String;ILjavax/swing/Icon;",
                        ][..],
                    ),
                    (
                        "Confirm",
                        "I",
                        &[
                            "",
                            "Ljava/lang/String;I",
                            "Ljava/lang/String;II",
                            "Ljava/lang/String;IILjavax/swing/Icon;",
                        ][..],
                    ),
                    (
                        "Option",
                        "I",
                        &[
                            "Ljava/lang/String;IILjavax/swing/Icon;[Ljava/lang/Object;Ljava/lang/Object;",
                        ][..],
                    ),
                    ("Input", title, &["", "Ljava/lang/String;I"][..]),
                    (
                        "Input",
                        OBJ,
                        &[
                            "Ljava/lang/String;ILjavax/swing/Icon;[Ljava/lang/Object;Ljava/lang/Object;",
                        ][..],
                    ),
                ] {
                    for tail in endings {
                        f.declare_method(
                            a | STATIC,
                            &format!("{prefix}{kind}Dialog"),
                            &format!("({AWT_COMP}{OBJ}{tail}){result}"),
                        );
                    }
                }
            }
        }
        _ => unreachable!(),
    }
}
