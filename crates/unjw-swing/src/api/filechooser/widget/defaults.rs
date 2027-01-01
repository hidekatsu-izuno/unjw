//! State available to BasicFileChooserUI subclasses and their file views.
use super::*;

pub const ICON: &str = "Ljavax/swing/Icon;";
pub const TABLE: &str = "Ljava/util/Hashtable;";
pub const PANEL: &str = "Ljavax/swing/JPanel;";
pub const BUTTON: &str = "(Ljavax/swing/JFileChooser;)Ljavax/swing/JButton;";
pub const CACHE: &str = "(Ljava/io/File;Ljavax/swing/Icon;)V";
pub const VIEW_ICONS: &[&str] = &[
    "directoryIcon",
    "fileIcon",
    "computerIcon",
    "hardDriveIcon",
    "floppyDriveIcon",
];
pub const BUTTON_ICONS: &[&str] = &[
    "newFolderIcon",
    "upFolderIcon",
    "homeFolderIcon",
    "listViewIcon",
    "detailsViewIcon",
    "viewMenuIcon",
];
pub const BUTTONS: &[(&str, &str, &str)] = &[
    ("saveButton", "Save", "Save selected file"),
    ("openButton", "Open", "Open selected file"),
    ("cancelButton", "Cancel", "Abort file chooser dialog"),
    ("updateButton", "Update", "Update directory listing"),
    ("helpButton", "Help", "FileChooser help"),
    ("directoryOpenButton", "Open", "Open selected directory"),
];

pub(super) fn declare(f: &mut Definition, name: &str) {
    let a = PUBLIC | NATIVE;
    let p = PROTECTED | NATIVE;
    if name == BASIC_VIEW {
        f.declare_field(PROTECTED, "iconCache", TABLE);
        f.declare_method(a, "clearIconCache", "()V");
        f.declare_method(a, "cacheIcon", CACHE);
        f.declare_method(a, "getCachedIcon", FILE_ICON);
        f.declare_method(a, "isHidden", TRAVERSE);
        return;
    }
    if name != BASIC {
        return;
    }
    for key in VIEW_ICONS.iter().chain(BUTTON_ICONS) {
        f.declare_field(PROTECTED, key, ICON);
    }
    for &(key, _, _) in BUTTONS {
        for (suffix, desc) in [("Text", TEXT), ("ToolTipText", TEXT), ("Mnemonic", "I")] {
            f.declare_field(PROTECTED, &format!("{key}{suffix}"), desc);
        }
    }
    for key in [
        "openDialogTitleText",
        "saveDialogTitleText",
        "fileDescriptionText",
        "directoryDescriptionText",
    ] {
        f.declare_field(
            if key.ends_with("DescriptionText") {
                0
            } else {
                PRIVATE
            },
            key,
            TEXT,
        );
    }
    f.declare_field(PRIVATE, "directorySelected", "Z");
    f.declare_field(PRIVATE, "directory", FILE_TYPE);
    f.declare_field(PRIVATE, "accessoryPanel", PANEL);
    f.declare_field(
        PRIVATE,
        "propertyChangeListener",
        "Ljava/beans/PropertyChangeListener;",
    );
    for prefix in ["install", "uninstall"] {
        for suffix in ["Defaults", "Icons", "Strings", "Components", "Listeners"] {
            f.declare_method(
                if suffix == "Components" { a } else { p },
                &format!("{prefix}{suffix}"),
                CHOOSER_ARG,
            );
        }
    }
    for (key, desc) in [
        ("setDirectorySelected", "(Z)V"),
        ("isDirectorySelected", "()Z"),
        ("setDirectory", SET_FILE),
        ("getDirectory", GET_FILE),
        ("getApproveButton", BUTTON),
    ] {
        f.declare_method(p, key, desc);
    }
    for (key, desc) in [
        ("getAccessoryPanel", "()Ljavax/swing/JPanel;"),
        ("getDefaultButton", BUTTON),
        ("clearIconCache", "()V"),
        ("getApproveButtonToolTipText", UI_TEXT),
        ("getApproveButtonMnemonic", "(Ljavax/swing/JFileChooser;)I"),
        ("getFileName", GET_TEXT),
        ("getDirectoryName", GET_TEXT),
        ("setFileName", SET_TEXT),
        ("setDirectoryName", SET_TEXT),
        (
            "createPropertyChangeListener",
            "(Ljavax/swing/JFileChooser;)Ljava/beans/PropertyChangeListener;",
        ),
    ] {
        f.declare_method(a, key, desc);
    }
}
