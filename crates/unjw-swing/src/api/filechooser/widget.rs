//! JFileChooser and its Basic, Metal and Synth file chooser delegates.
use super::*;
pub mod actions;
pub mod defaults;
pub mod directory;
pub mod metal;
pub mod pane;
pub const CHOOSER: &str = "javax/swing/JFileChooser";
pub const UI: &str = "javax/swing/plaf/FileChooserUI";
pub const BASIC: &str = "javax/swing/plaf/basic/BasicFileChooserUI";
pub const METAL: &str = "javax/swing/plaf/metal/MetalFileChooserUI";
pub const SYNTH: &str = "javax/swing/internal/plaf/synth/SynthFileChooserUI";
pub const SYNTH_IMPL: &str = "javax/swing/internal/plaf/synth/SynthFileChooserUIImpl";
pub const ALL: &str = "javax/swing/plaf/basic/BasicFileChooserUI$AcceptAllFileFilter";
pub const BASIC_VIEW: &str = "javax/swing/plaf/basic/BasicFileChooserUI$BasicFileView";
pub const CHOOSER_TYPE: &str = "Ljavax/swing/JFileChooser;";
pub const CHOOSER_ARG: &str = "(Ljavax/swing/JFileChooser;)V";
pub const UI_ARG: &str = "(Ljavax/swing/plaf/basic/BasicFileChooserUI;)V";
pub const GET_UI: &str = "()Ljavax/swing/plaf/FileChooserUI;";
pub const GET_FS: &str = "()Ljavax/swing/filechooser/FileSystemView;";
pub const SET_FS: &str = "(Ljavax/swing/filechooser/FileSystemView;)V";
pub const VIEW_TYPE: &str = "Ljavax/swing/filechooser/FileView;";
pub const GET_VIEW: &str = "()Ljavax/swing/filechooser/FileView;";
pub const FILTER_TYPE: &str = "Ljavax/swing/filechooser/FileFilter;";
pub const FILTERS: &str = "[Ljavax/swing/filechooser/FileFilter;";
pub const GET_FILTERS: &str = "()[Ljavax/swing/filechooser/FileFilter;";
pub const GET_FILTER: &str = "()Ljavax/swing/filechooser/FileFilter;";
pub const SET_FILTER: &str = "(Ljavax/swing/filechooser/FileFilter;)V";
pub const REMOVE_FILTER: &str = "(Ljavax/swing/filechooser/FileFilter;)Z";
pub const FILE_TYPE: &str = "Ljava/io/File;";
pub const GET_FILE: &str = "()Ljava/io/File;";
pub const SET_FILE: &str = "(Ljava/io/File;)V";
pub const SET_FILES: &str = "([Ljava/io/File;)V";
pub const TEXT: &str = "Ljava/lang/String;";
pub const GET_TEXT: &str = "()Ljava/lang/String;";
pub const SET_TEXT: &str = "(Ljava/lang/String;)V";
pub const FILE_TEXT: &str = "(Ljava/io/File;)Ljava/lang/String;";
pub const FILE_ICON: &str = "(Ljava/io/File;)Ljavax/swing/Icon;";
pub const TRAVERSE: &str = "(Ljava/io/File;)Ljava/lang/Boolean;";
pub const UI_FILTER: &str = "(Ljavax/swing/JFileChooser;)Ljavax/swing/filechooser/FileFilter;";
pub const UI_VIEW: &str = "(Ljavax/swing/JFileChooser;)Ljavax/swing/filechooser/FileView;";
pub const UI_TEXT: &str = "(Ljavax/swing/JFileChooser;)Ljava/lang/String;";
pub const UI_VISIBLE: &str = "(Ljavax/swing/JFileChooser;Ljava/io/File;)V";
pub const LIST: &str = "Ljava/util/Vector;";
pub const ACTION_CMD: &str = "(Ljava/lang/String;)V";
pub const SHOW: &str = "(Ljava/awt/Component;Ljava/lang/String;)I";
pub const CREATE: &str = "(Ljava/awt/Component;)Ljavax/swing/JDialog;";
pub const C_FILE_FS: &str = "(Ljava/io/File;Ljavax/swing/filechooser/FileSystemView;)V";
pub const C_PATH_FS: &str = "(Ljava/lang/String;Ljavax/swing/filechooser/FileSystemView;)V";
pub const PROPS: &[(&str, &str, &str, &str, &str)] = &[
    (
        "DialogTitle",
        "dialogTitle",
        TEXT,
        "DialogTitleChangedProperty",
        "DIALOG_TITLE_CHANGED_PROPERTY",
    ),
    (
        "DialogType",
        "dialogType",
        "I",
        "DialogTypeChangedProperty",
        "DIALOG_TYPE_CHANGED_PROPERTY",
    ),
    (
        "ApproveButtonText",
        "approveButtonText",
        TEXT,
        "ApproveButtonTextChangedProperty",
        "APPROVE_BUTTON_TEXT_CHANGED_PROPERTY",
    ),
    (
        "ApproveButtonToolTipText",
        "approveButtonToolTipText",
        TEXT,
        "ApproveButtonToolTipTextChangedProperty",
        "APPROVE_BUTTON_TOOL_TIP_TEXT_CHANGED_PROPERTY",
    ),
    (
        "ApproveButtonMnemonic",
        "approveButtonMnemonic",
        "I",
        "ApproveButtonMnemonicChangedProperty",
        "APPROVE_BUTTON_MNEMONIC_CHANGED_PROPERTY",
    ),
    (
        "ControlButtonsAreShown",
        "controlsShown",
        "Z",
        "ControlButtonsAreShownChangedProperty",
        "CONTROL_BUTTONS_ARE_SHOWN_CHANGED_PROPERTY",
    ),
    (
        "CurrentDirectory",
        "currentDirectory",
        FILE_TYPE,
        "directoryChanged",
        "DIRECTORY_CHANGED_PROPERTY",
    ),
    (
        "SelectedFile",
        "selectedFile",
        FILE_TYPE,
        "SelectedFileChangedProperty",
        "SELECTED_FILE_CHANGED_PROPERTY",
    ),
    (
        "SelectedFiles",
        "selectedFiles",
        FILES,
        "SelectedFilesChangedProperty",
        "SELECTED_FILES_CHANGED_PROPERTY",
    ),
    (
        "MultiSelectionEnabled",
        "multiSelectionEnabled",
        "Z",
        "MultiSelectionEnabledChangedProperty",
        "MULTI_SELECTION_ENABLED_CHANGED_PROPERTY",
    ),
    (
        "FileHidingEnabled",
        "useFileHiding",
        "Z",
        "FileHidingChanged",
        "FILE_HIDING_CHANGED_PROPERTY",
    ),
    (
        "FileSelectionMode",
        "fileSelectionMode",
        "I",
        "fileSelectionChanged",
        "FILE_SELECTION_MODE_CHANGED_PROPERTY",
    ),
    (
        "FileFilter",
        "fileFilter",
        FILTER_TYPE,
        "fileFilterChanged",
        "FILE_FILTER_CHANGED_PROPERTY",
    ),
    (
        "AcceptAllFileFilterUsed",
        "useAcceptAllFileFilter",
        "Z",
        "acceptAllFileFilterUsedChanged",
        "ACCEPT_ALL_FILE_FILTER_USED_CHANGED_PROPERTY",
    ),
    (
        "Accessory",
        "accessory",
        "Ljavax/swing/JComponent;",
        "AccessoryChangedProperty",
        "ACCESSORY_CHANGED_PROPERTY",
    ),
    (
        "FileView",
        "fileView",
        VIEW_TYPE,
        "fileViewChanged",
        "FILE_VIEW_CHANGED_PROPERTY",
    ),
    (
        "FileSystemView",
        "fileSystemView",
        FS_TYPE,
        "FileSystemViewChanged",
        "FILE_SYSTEM_VIEW_CHANGED_PROPERTY",
    ),
];
pub const CHANGED: &str = "ChoosableFileFilterChangedProperty";
pub fn binding(name: &str) -> bool {
    pane::binding(name)
        || metal::binding(name)
        || directory::binding(name)
        || actions::binding(name)
        || matches!(
            name,
            CHOOSER | BASIC | METAL | SYNTH | SYNTH_IMPL | ALL | BASIC_VIEW
        )
}
pub(super) fn declare(f: &mut Definition, name: &str) {
    if pane::declare(f, name)
        || metal::declare(f, name)
        || directory::declare(f, name)
        || actions::declare(f, name)
    {
        return;
    }
    defaults::declare(f, name);
    let a = PUBLIC | NATIVE;
    if name == ALL || name == BASIC_VIEW {
        f.super_class = Some(if name == ALL { FILTER } else { VIEW }.into());
        f.declare_method(a, "<init>", UI_ARG);
        if name == ALL {
            f.declare_method(a, "accept", FILE_TEST);
            f.declare_method(a, "getDescription", GET_TEXT);
        } else {
            f.declare_field(
                FINAL | SYNTHETIC,
                "this$0",
                "Ljavax/swing/plaf/basic/BasicFileChooserUI;",
            );
            for k in ["getName", "getDescription", "getTypeDescription"] {
                f.declare_method(a, k, FILE_TEXT);
            }
            f.declare_method(a, "getIcon", FILE_ICON);
        }
        return;
    }
    if name != CHOOSER {
        let parent = match name {
            BASIC => UI,
            SYNTH_IMPL => SYNTH,
            _ => BASIC,
        };
        f.super_class = Some(parent.into());
        if name == SYNTH {
            f.access |= ABSTRACT;
        }
        f.declare_method(a, "<init>", CHOOSER_ARG);
        f.declare_method(a | SYNTHETIC, "<init>", "()V");
        f.declare_method(a | STATIC, "createUI", laf::GET_UI);
        if matches!(name, METAL | SYNTH_IMPL) {
            f.declare_method(a, "rescanCurrentDirectory", CHOOSER_ARG);
        }
        if name == BASIC {
            f.declare_field(PRIVATE, "chooser", CHOOSER_TYPE);
            f.declare_field(PRIVATE, "acceptAllFileFilter", FILTER_TYPE);
            f.declare_field(PRIVATE, "fileView", VIEW_TYPE);
            f.declare_method(a, "getFileChooser", "()Ljavax/swing/JFileChooser;");
            for k in ["installUI", "uninstallUI"] {
                f.declare_method(a, k, "(Ljavax/swing/JComponent;)V");
            }
            for &(k, d) in laf::delegate_methods(UI).unwrap() {
                f.declare_method(a, k, d);
            }
        }
        return;
    }
    f.super_class = Some(component::COMPONENT.into());
    f.interfaces.push("javax/accessibility/Accessible".into());
    for (name, val) in [
        ("OPEN_DIALOG", 0),
        ("SAVE_DIALOG", 1),
        ("CUSTOM_DIALOG", 2),
        ("CANCEL_OPTION", 1),
        ("APPROVE_OPTION", 0),
        ("ERROR_OPTION", -1),
        ("FILES_ONLY", 0),
        ("DIRECTORIES_ONLY", 1),
        ("FILES_AND_DIRECTORIES", 2),
    ] {
        let id = f.literal(Literal::Integer(val));
        f.declare_field(PUBLIC | STATIC | FINAL, name, "I");
        f.fields.last_mut().unwrap().constant = Some(id);
    }
    for (k, v) in [
        ("CANCEL_SELECTION", "CancelSelection"),
        ("APPROVE_SELECTION", "ApproveSelection"),
        ("CHOOSABLE_FILE_FILTER_CHANGED_PROPERTY", CHANGED),
    ] {
        string_constant(f, PUBLIC, k, v);
    }
    for &(suffix, field, ty, property, key) in PROPS {
        string_constant(f, PUBLIC, key, property);
        f.declare_field(PRIVATE, field, ty);
        let prefix = if ty == "Z" && suffix != "ControlButtonsAreShown" {
            "is"
        } else {
            "get"
        };
        f.declare_method(a, &format!("{prefix}{suffix}"), &format!("(){ty}"));
        f.declare_method(a, &format!("set{suffix}"), &format!("({ty})V"));
    }
    for d in ["()V", SET_FILE, SET_TEXT, SET_FS, C_FILE_FS, C_PATH_FS] {
        f.declare_method(a, "<init>", d);
    }
    f.declare_field(PRIVATE, "dragEnabled", "Z");
    f.declare_field(PRIVATE, "filters", LIST);
    f.declare_field(PRIVATE, "returnValue", "I");
    f.declare_method(PROTECTED | NATIVE, "setup", SET_FS);
    f.declare_method(PROTECTED | NATIVE, "fireActionPerformed", ACTION_CMD);
    f.declare_method(PROTECTED | NATIVE, "createDialog", CREATE);
    f.declare_method(PRIVATE | NATIVE, "fireActionPerformed", button::ACTION_DESC);
    f.declare_method(
        a | BRIDGE | SYNTHETIC,
        "getUI",
        "()Ljavax/swing/plaf/ComponentUI;",
    );
    for (k, d) in [
        ("getUI", GET_UI),
        ("getUIClassID", GET_TEXT),
        ("updateUI", "()V"),
        ("getDragEnabled", "()Z"),
        ("setDragEnabled", "(Z)V"),
        ("changeToParentDirectory", "()V"),
        ("rescanCurrentDirectory", "()V"),
        ("ensureFileIsVisible", SET_FILE),
        ("setApproveButtonMnemonic", "(C)V"),
        ("getChoosableFileFilters", GET_FILTERS),
        ("addChoosableFileFilter", SET_FILTER),
        ("removeChoosableFileFilter", REMOVE_FILTER),
        ("resetChoosableFileFilters", "()V"),
        ("getAcceptAllFileFilter", GET_FILTER),
        ("isFileSelectionEnabled", "()Z"),
        ("isDirectorySelectionEnabled", "()Z"),
        ("getName", FILE_TEXT),
        ("getDescription", FILE_TEXT),
        ("getTypeDescription", FILE_TEXT),
        ("getIcon", FILE_ICON),
        ("isTraversable", FILE_TEST),
        ("accept", FILE_TEST),
        ("approveSelection", "()V"),
        ("cancelSelection", "()V"),
        ("addActionListener", "(Ljava/awt/event/ActionListener;)V"),
        ("removeActionListener", "(Ljava/awt/event/ActionListener;)V"),
        ("getActionListeners", "()[Ljava/awt/event/ActionListener;"),
        ("showDialog", SHOW),
        ("showOpenDialog", "(Ljava/awt/Component;)I"),
        ("showSaveDialog", "(Ljava/awt/Component;)I"),
    ] {
        f.declare_method(a, k, d);
    }
}
