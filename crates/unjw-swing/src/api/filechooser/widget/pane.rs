//! FilePane is shared by the Metal and Synth chooser delegates.
use super::*;
pub const PANE: &str = "javax/swing/internal/FilePane";
pub const OWNER: &str = "Ljavax/swing/internal/FilePane;";
pub const INNER: &str = "(Ljavax/swing/internal/FilePane;)V";
pub const ACCESS: &str = "javax/swing/internal/FilePane$FileChooserUIAccessor";
pub const ACCESS_REF: &str = "Ljavax/swing/internal/FilePane$FileChooserUIAccessor;";
pub const INIT: &str = "(Ljavax/swing/internal/FilePane$FileChooserUIAccessor;)V";
pub const METAL_ACCESS: &str =
    "javax/swing/plaf/metal/MetalFileChooserUI$MetalFileChooserUIAccessor";
pub const SYNTH_ACCESS: &str =
    "javax/swing/internal/plaf/synth/SynthFileChooserUIImpl$SynthFileChooserUIAccessor";
pub const RENDERER: &str = "javax/swing/internal/FilePane$FileRenderer";
pub const MODEL: &str = "javax/swing/internal/FilePane$DetailsTableModel";
pub const COMMAND: &str = "javax/swing/internal/FilePane$FilePaneAction";
pub const CMD_INIT: &str = "(Ljavax/swing/internal/FilePane;Ljava/lang/String;)V";
pub const VIEW: &str = "javax/swing/internal/FilePane$ViewTypeAction";
pub const VIEW_INIT: &str = "(Ljavax/swing/internal/FilePane;I)V";
pub const HANDLER: &str = "javax/swing/internal/FilePane$Handler";
pub const FILTERS: &str = "javax/swing/internal/FilePane$FilterKeys";
pub const FILTER_KEYS: &str = "(Ljavax/swing/JComboBox;)V";
pub const ACTIONS: &str = "[Ljavax/swing/Action;";
pub const GET_ACTIONS: &str = "()[Ljavax/swing/Action;";
pub const ADD_ACTIONS: &str = "(Ljavax/swing/ActionMap;[Ljavax/swing/Action;)V";
pub const VIEW_ACTION: &str = "(I)Ljavax/swing/Action;";
pub const PANEL: &str = "()Ljavax/swing/JPanel;";
pub const GET_BOX: &str = "()Ljavax/swing/JFileChooser;";
pub const CLICK: &str = "(Ljavax/swing/JList;)Ljava/awt/event/MouseListener;";
pub const SELECT: &str = "()Ljavax/swing/event/ListSelectionListener;";
pub const MENU: &str = "()Ljavax/swing/JMenu;";
pub const POPUP: &str = "()Ljavax/swing/JPopupMenu;";
pub const SHELL: &str = "(Ljavax/swing/JFileChooser;)Z";
pub const SELECTION: &str = "Ljavax/swing/ListSelectionModel;";
pub const TABLE: &str = "Ljavax/swing/JTable;";
pub const ACCESSORS: &[(&str, &str)] = &[
    ("getFileChooser", GET_BOX),
    ("getModel", directory::GET_MODEL),
    ("createList", PANEL),
    ("createDetailsView", PANEL),
    ("isDirectorySelected", "()Z"),
    ("getDirectory", GET_FILE),
    ("getApproveSelectionAction", actions::GET_ACTION),
    ("getNewFolderAction", actions::GET_ACTION),
    ("getChangeToParentDirectoryAction", actions::GET_ACTION),
    ("createDoubleClickListener", CLICK),
    ("createListSelectionListener", SELECT),
];
pub const COMMANDS: [(&str, &str); 8] = [
    ("APPROVE_SELECTION", "approveSelection"),
    ("CANCEL", "cancelSelection"),
    ("EDIT_FILE_NAME", "editFileName"),
    ("REFRESH", "refresh"),
    ("CHANGE_TO_PARENT_DIRECTORY", "Go Up"),
    ("NEW_FOLDER", "New Folder"),
    ("VIEW_LIST", "viewTypeList"),
    ("VIEW_DETAILS", "viewTypeDetails"),
];
pub fn binding(n: &str) -> bool {
    matches!(
        n,
        PANE | ACCESS
            | FILTERS
            | RENDERER
            | MODEL
            | COMMAND
            | VIEW
            | METAL_ACCESS
            | SYNTH_ACCESS
            | HANDLER
    )
}
pub fn handles(n: &str, k: &str) -> bool {
    binding(n) || matches!(n, METAL | SYNTH_IMPL) && k.starts_with("pane$")
}
pub(super) fn declare(f: &mut Definition, n: &str) -> bool {
    let a = PUBLIC | NATIVE;
    let p = PROTECTED | NATIVE;
    match n {
        FILTERS => {
            f.interfaces.push(combo::MANAGER.into());
            f.declare_field(PRIVATE, "filters", combo::BOX_TYPE);
            f.declare_method(NATIVE, "<init>", FILTER_KEYS);
            f.declare_method(a, "selectionForKey", combo::SELECT);
        }
        METAL | SYNTH_IMPL => {
            f.declare_field(0, "filePane", OWNER);
            for &(key, d) in ACCESSORS {
                f.declare_method(NATIVE | SYNTHETIC, &format!("pane${key}"), d);
            }
            return false;
        }
        ACCESS | METAL_ACCESS | SYNTH_ACCESS => {
            if n == ACCESS {
                f.access |= INTERFACE | ABSTRACT;
            } else {
                f.interfaces.push(ACCESS.into());
                let synth = n == SYNTH_ACCESS;
                f.declare_field(
                    FINAL | SYNTHETIC,
                    "this$0",
                    if synth {
                        metal::synth::OWNER
                    } else {
                        metal::OWNER
                    },
                );
                f.declare_method(
                    NATIVE,
                    "<init>",
                    if synth {
                        metal::synth::INIT
                    } else {
                        metal::INIT
                    },
                );
            }
            for &(key, d) in ACCESSORS {
                f.declare_method(if n == ACCESS { PUBLIC | ABSTRACT } else { a }, key, d);
            }
        }
        PANE => {
            f.super_class = Some("javax/swing/JPanel".into());
            f.interfaces
                .push("java/beans/PropertyChangeListener".into());
            for (key, v) in COMMANDS {
                string_constant(f, PUBLIC, &format!("ACTION_{key}"), v);
            }
            for (key, v) in [("VIEWTYPE_LIST", 0), ("VIEWTYPE_DETAILS", 1)] {
                let i = f.literal(Literal::Integer(v));
                f.declare_field(PUBLIC | STATIC | FINAL, key, "I");
                f.fields.last_mut().unwrap().constant = Some(i);
            }
            for (field, d) in [
                ("fileChooserUIAccessor", ACCESS_REF),
                ("viewType", "I"),
                ("list", jlist::LTYPE),
                ("detailsTable", TABLE),
                ("listSelectionModel", SELECTION),
                ("listPanel", defaults::PANEL),
                ("detailsPanel", defaults::PANEL),
                ("actions", ACTIONS),
                ("viewMenu", "Ljavax/swing/JMenu;"),
                ("popup", "Ljavax/swing/JPopupMenu;"),
                ("handler", "Ljavax/swing/internal/FilePane$Handler;"),
                ("readOnly", "Z"),
            ] {
                f.declare_field(0, field, d);
            }
            f.declare_field(PROTECTED, "newFolderAction", actions::ACTION_TYPE);
            for (key, d) in [
                ("installFilterKeys", FILTER_KEYS),
                ("addActionsToMap", ADD_ACTIONS),
                ("usesShellFolder", SHELL),
            ] {
                f.declare_method(a | STATIC, key, d);
            }
            for (key, d) in [
                ("<init>", INIT),
                ("uninstallUI", "()V"),
                ("getViewType", "()I"),
                ("setViewType", "(I)V"),
                ("getViewTypeAction", VIEW_ACTION),
                ("getActions", GET_ACTIONS),
                ("createList", PANEL),
                ("createDetailsView", PANEL),
                ("createListSelectionListener", SELECT),
                ("getNewFolderAction", actions::GET_ACTION),
                ("propertyChange", directory::CHANGE),
                ("ensureFileIsVisible", UI_VISIBLE),
                ("rescanCurrentDirectory", "()V"),
                ("clearSelection", "()V"),
                ("getViewMenu", MENU),
                ("getComponentPopupMenu", POPUP),
                ("canWrite", FILE_TEST),
            ] {
                f.declare_method(a, key, d);
            }
            for (key, d) in [
                ("getFileChooser", GET_BOX),
                ("getModel", directory::GET_MODEL),
                ("installDefaults", "()V"),
                ("createActionMap", "()V"),
                (
                    "getMouseHandler",
                    "()Ljavax/swing/internal/FilePane$Handler;",
                ),
                ("isDirectorySelected", "()Z"),
                ("getDirectory", GET_FILE),
            ] {
                f.declare_method(p, key, d);
            }
        }
        RENDERER | MODEL | COMMAND | VIEW | HANDLER => {
            f.declare_field(SYNTHETIC | FINAL, "this$0", OWNER);
            f.declare_method(
                if n == RENDERER { p } else { NATIVE },
                "<init>",
                match n {
                    COMMAND => CMD_INIT,
                    VIEW => VIEW_INIT,
                    _ => INNER,
                },
            );
            match n {
                RENDERER => {
                    f.super_class = Some(jlist::RENDERER.into());
                    f.declare_method(a, "getListCellRendererComponent", jlist::RENDER);
                }
                MODEL => {
                    f.super_class = Some(table::TABLE_BASE.into());
                    f.interfaces.push(list::DATA_LISTENER.into());
                    for k in list::CALLBACKS {
                        f.declare_method(a, k, "(Ljavax/swing/event/ListDataEvent;)V");
                    }
                    for (key, d) in [
                        ("getRowCount", "()I"),
                        ("getColumnCount", "()I"),
                        ("getColumnName", "(I)Ljava/lang/String;"),
                        ("getValueAt", "(II)Ljava/lang/Object;"),
                        ("isCellEditable", "(II)Z"),
                        ("setValueAt", "(Ljava/lang/Object;II)V"),
                    ] {
                        f.declare_method(a, key, d);
                    }
                }
                HANDLER => {
                    f.super_class = Some("java/awt/event/MouseAdapter".into());
                    f.declare_method(a, "mouseClicked", directory::MOUSE_EVENT);
                }
                _ => {
                    f.super_class = Some(action::ACTION.into());
                    f.declare_field(PRIVATE, "command", TEXT);
                    f.declare_method(a, "actionPerformed", button::ACTION_DESC);
                    f.declare_method(a, "isEnabled", "()Z");
                }
            }
        }
        _ => return false,
    }
    true
}
