//! Component construction and property notifications for MetalFileChooserUI.
use super::*;
pub const LISTENER: &str = "javax/swing/plaf/metal/MetalFileChooserUI$ChooserListener";
pub const APPROVE: &str = "Ljavax/swing/JButton;";
pub const INPUT: &str = "Ljavax/swing/JTextField;";
pub const PANEL: &str = "()Ljavax/swing/JPanel;";
pub const MAKE_PANEL: &str = "(Ljavax/swing/JFileChooser;)Ljavax/swing/JPanel;";
pub const MAP: &str = "()Ljavax/swing/ActionMap;";
pub const PROPERTY: &str = "(Ljavax/swing/JFileChooser;)Ljava/beans/PropertyChangeListener;";
pub const FIELDS: &[(&str, &str)] = &[
    ("approveButton", APPROVE),
    ("cancelButton", APPROVE),
    ("fileNameTextField", INPUT),
    ("buttonPanel", defaults::PANEL),
    ("bottomPanel", defaults::PANEL),
    (
        "filterComboBoxModel",
        "Ljavax/swing/plaf/metal/MetalFileChooserUI$FilterComboBoxModel;",
    ),
];
const PUBLIC_METHODS: &[(&str, &str)] = &[
    ("installUI", tree_ui::INSTALL),
    ("uninstallUI", tree_ui::INSTALL),
    ("installComponents", CHOOSER_ARG),
    ("uninstallComponents", CHOOSER_ARG),
    ("getFileName", GET_TEXT),
    ("getDirectoryName", GET_TEXT),
    ("setFileName", SET_TEXT),
    ("setDirectoryName", SET_TEXT),
    ("createPropertyChangeListener", PROPERTY),
    ("createListSelectionListener", directory::SELECTION),
    ("ensureFileIsVisible", UI_VISIBLE),
    ("valueChanged", selection::CHANGED_DESC),
    ("getPreferredSize", tree_ui::SIZE),
    ("getMinimumSize", tree_ui::SIZE),
    ("getMaximumSize", tree_ui::SIZE),
];
const PROTECTED_METHODS: &[(&str, &str)] = &[
    ("getApproveButton", defaults::BUTTON),
    ("getButtonPanel", PANEL),
    ("getBottomPanel", PANEL),
    ("addControlButtons", "()V"),
    ("removeControlButtons", "()V"),
    ("installStrings", CHOOSER_ARG),
    ("installListeners", CHOOSER_ARG),
    ("getActionMap", MAP),
    ("createActionMap", MAP),
    ("createList", MAKE_PANEL),
    ("createDetailsView", MAKE_PANEL),
    ("setDirectorySelected", "(Z)V"),
];
pub fn handles(n: &str, k: &str) -> bool {
    n == LISTENER
        || n == METAL
            && (PUBLIC_METHODS
                .iter()
                .chain(PROTECTED_METHODS)
                .any(|i| i.0 == k)
                || matches!(k, "fileNameString" | "refreshApproval" | "chooserChanged"))
}
pub(super) fn declare(f: &mut Definition, n: &str) -> bool {
    let a = PUBLIC | NATIVE;
    if n == LISTENER {
        f.interfaces
            .push("java/beans/PropertyChangeListener".into());
        f.declare_field(SYNTHETIC | FINAL, "this$0", OWNER);
        f.declare_method(NATIVE, "<init>", INIT);
        f.declare_method(a, "propertyChange", directory::CHANGE);
        return true;
    }
    if n == METAL {
        for &(field, ty) in FIELDS {
            f.declare_field(PRIVATE, field, ty);
        }
        for &(key, desc) in PUBLIC_METHODS {
            f.declare_method(a, key, desc);
        }
        for &(key, desc) in PROTECTED_METHODS {
            f.declare_method(PROTECTED | NATIVE, key, desc);
        }
        f.declare_method(NATIVE, "chooserChanged", directory::CHANGE);
        f.declare_method(PRIVATE | NATIVE, "fileNameString", FILE_TEXT);
        f.declare_method(PRIVATE | NATIVE, "refreshApproval", "()V");
    }
    false
}
