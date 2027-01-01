use super::*;
pub mod extras;
pub const CHOICE: &str = "javax/swing/tree/DefaultTreeSelectionModel";
pub const CONTRACT: &str = "javax/swing/tree/TreeSelectionModel";
pub const MAPPER: &str = "javax/swing/tree/RowMapper";
pub const MAP_DESC: &str = "Ljavax/swing/tree/RowMapper;";
pub const MAP_ROWS: &str = "([Ljavax/swing/tree/TreePath;)[I";
pub const PATH_LISTENER: &str = "javax/swing/event/TreeSelectionListener";
pub const LISTEN: &str = "(Ljavax/swing/event/TreeSelectionListener;)V";
pub const FIRE: &str = "(Ljavax/swing/event/TreeSelectionEvent;)V";
pub const TREE_EDIT: &str = "(I[Ljavax/swing/tree/TreePath;)V";
pub const LIST_MODEL: &str = "Ljavax/swing/DefaultListSelectionModel;";
pub const REG_DESC: &str = "Ljavax/swing/event/EventListenerList;";
pub const PROP_DESC: &str = "Ljavax/swing/event/SwingPropertyChangeSupport;";
pub const GET_PATHS: &str = "()[Ljavax/swing/tree/TreePath;";
pub const GET_PATH: &str = "()Ljavax/swing/tree/TreePath;";
pub(super) fn declare(f: &mut Definition, name: &str) -> bool {
    if matches!(name, CHOICE | extras::PLACE) {
        extras::declare(f, name);
        if name == extras::PLACE {
            return true;
        }
    }
    if name == MAPPER {
        f.access |= INTERFACE | ABSTRACT;
        f.declare_method(PUBLIC | ABSTRACT, "getRowsForPaths", MAP_ROWS);
        return true;
    }
    if !matches!(name, CHOICE | CONTRACT) {
        return false;
    }
    let a = PUBLIC | NATIVE;
    let api = if name == CONTRACT {
        f.access |= INTERFACE | ABSTRACT;
        PUBLIC | ABSTRACT
    } else {
        f.interfaces.extend([
            CONTRACT.into(),
            "java/lang/Cloneable".into(),
            "java/io/Serializable".into(),
        ]);
        string_constant(f, PUBLIC, "SELECTION_MODE_PROPERTY", "selectionMode");
        for k in ["uniquePaths", "lastPaths"] {
            f.declare_field(PRIVATE, k, "Ljava/util/Hashtable;");
        }
        for (k, d) in [
            ("changeSupport", PROP_DESC),
            ("selection", events::PATHS_TYPE),
            ("listenerList", REG_DESC),
            ("rowMapper", MAP_DESC),
            ("listSelectionModel", LIST_MODEL),
            ("selectionMode", "I"),
            ("leadPath", events::PATH_TYPE),
            ("leadIndex", "I"),
            ("leadRow", "I"),
        ] {
            f.declare_field(
                if k == "rowMapper" {
                    PROTECTED | TRANSIENT
                } else {
                    PROTECTED
                },
                k,
                d,
            );
        }
        f.declare_method(a, "<init>", "()V");
        f.declare_method(
            a,
            "getTreeSelectionListeners",
            "()[Ljavax/swing/event/TreeSelectionListener;",
        );
        f.declare_method(a, "getPropertyChangeListeners", column::PROPERTY_LIST);
        f.declare_method(
            a,
            "getListeners",
            "(Ljava/lang/Class;)[Ljava/util/EventListener;",
        );
        f.declare_method(PROTECTED | NATIVE, "fireValueChanged", FIRE);
        f.declare_method(PROTECTED | NATIVE, "updateLeadIndex", "()V");
        f.declare_method(PROTECTED | NATIVE, "insureUniqueness", "()V");
        f.declare_method(PROTECTED | NATIVE, "insureRowContinuity", "()V");
        f.declare_method(PRIVATE | NATIVE, "editSelection", TREE_EDIT);
        f.declare_method(PRIVATE | NATIVE, "refreshRows", "()V");
        a
    };
    for (k, d) in [
        ("setSelectionMode", "(I)V"),
        ("getSelectionMode", "()I"),
        ("getSelectionPath", GET_PATH),
        ("getSelectionPaths", GET_PATHS),
        ("getSelectionCount", "()I"),
        ("isPathSelected", "(Ljavax/swing/tree/TreePath;)Z"),
        ("isSelectionEmpty", "()Z"),
        ("clearSelection", "()V"),
        ("setRowMapper", "(Ljavax/swing/tree/RowMapper;)V"),
        ("getRowMapper", "()Ljavax/swing/tree/RowMapper;"),
        ("getSelectionRows", "()[I"),
        ("getMinSelectionRow", "()I"),
        ("getMaxSelectionRow", "()I"),
        ("isRowSelected", "(I)Z"),
        ("resetRowSelection", "()V"),
        ("getLeadSelectionRow", "()I"),
        ("getLeadSelectionPath", GET_PATH),
        ("addPropertyChangeListener", column::PROPERTY_CALLBACK),
        ("removePropertyChangeListener", column::PROPERTY_CALLBACK),
        ("addTreeSelectionListener", LISTEN),
        ("removeTreeSelectionListener", LISTEN),
    ] {
        f.declare_method(api, k, d);
    }
    for prefix in ["set", "add", "remove"] {
        f.declare_method(
            api,
            &format!("{prefix}SelectionPath"),
            "(Ljavax/swing/tree/TreePath;)V",
        );
        f.declare_method(
            api,
            &format!("{prefix}SelectionPaths"),
            "([Ljavax/swing/tree/TreePath;)V",
        );
    }
    true
}
