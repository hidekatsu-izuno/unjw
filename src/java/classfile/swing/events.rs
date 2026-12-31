//! Event and listener contracts shared by Swing components.
use super::*;
pub(crate) const PREFIX: &str = "javax/swing/event/";
pub(crate) const REGISTRY: &str = "javax/swing/event/EventListenerList";
pub(crate) const ANCESTOR: &str = "javax/swing/event/AncestorEvent";
pub(crate) const HYPER: &str = "javax/swing/event/HyperlinkEvent";
pub(crate) const HYPER_KIND: &str = "javax/swing/event/HyperlinkEvent$EventType";
pub(crate) const HYPER_DESC: &str = "Ljavax/swing/event/HyperlinkEvent$EventType;";
pub(crate) const TREE_CHOICE: &str = "javax/swing/event/TreeSelectionEvent";
pub(crate) const CHOICE_INIT: &str = "(Ljava/lang/Object;[Ljavax/swing/tree/TreePath;[ZLjavax/swing/tree/TreePath;Ljavax/swing/tree/TreePath;)V";
pub(crate) const PATH_TYPE: &str = "Ljavax/swing/tree/TreePath;";
pub(crate) const PATHS_TYPE: &str = "[Ljavax/swing/tree/TreePath;";
pub(crate) const OBJECTS: &str = "[Ljava/lang/Object;";
pub(crate) const CARET: &str = "javax/swing/event/CaretEvent";
pub(crate) const TABLE_COLUMN: &str = "javax/swing/event/TableColumnModelEvent";
pub(crate) const EXPAND: &str = "javax/swing/event/TreeExpansionEvent";
pub(crate) fn binding(name: &str) -> bool {
    matches!(
        name,
        REGISTRY
            | ANCESTOR
            | HYPER
            | HYPER_KIND
            | TREE_CHOICE
            | CARET
            | TABLE_COLUMN
            | EXPAND
            | "javax/swing/event/MenuEvent"
            | "javax/swing/event/PopupMenuEvent"
    )
}
pub(crate) fn fields(name: &str) -> &'static [(&'static str, &'static str, &'static str)] {
    match name {
        ANCESTOR => &[
            ("ancestor", "Ljava/awt/Container;", "getAncestor"),
            (
                "ancestorParent",
                "Ljava/awt/Container;",
                "getAncestorParent",
            ),
        ],
        TABLE_COLUMN => &[
            ("fromIndex", "I", "getFromIndex"),
            ("toIndex", "I", "getToIndex"),
        ],
        EXPAND => &[("path", PATH_TYPE, "getPath")],
        TREE_CHOICE => &[
            ("paths", PATHS_TYPE, "getPaths"),
            ("areNew", "[Z", ""),
            ("oldLeadSelectionPath", PATH_TYPE, "getOldLeadSelectionPath"),
            ("newLeadSelectionPath", PATH_TYPE, "getNewLeadSelectionPath"),
        ],
        HYPER => &[
            ("type", HYPER_DESC, "getEventType"),
            ("u", "Ljava/net/URL;", "getURL"),
            ("desc", "Ljava/lang/String;", "getDescription"),
            (
                "sourceElement",
                "Ljavax/swing/text/Element;",
                "getSourceElement",
            ),
            ("inputEvent", "Ljava/awt/event/InputEvent;", "getInputEvent"),
        ],
        _ => &[],
    }
}
pub(super) fn declare(f: &mut ClassFile, name: &str) -> bool {
    let Some(short) = name.strip_prefix(PREFIX) else {
        return false;
    };
    let a = PUBLIC | NATIVE;
    if short.ends_with("Listener") {
        let (event, methods): (&str, &[&str]) = match short {
            "MenuDragMouseListener" => (
                "MenuDragMouseEvent",
                &[
                    "menuDragMouseEntered",
                    "menuDragMouseExited",
                    "menuDragMouseDragged",
                    "menuDragMouseReleased",
                ],
            ),
            "MenuKeyListener" => (
                "MenuKeyEvent",
                &["menuKeyTyped", "menuKeyPressed", "menuKeyReleased"],
            ),
            "CaretListener" => ("CaretEvent", &["caretUpdate"]),
            "CellEditorListener" => ("ChangeEvent", &["editingStopped", "editingCanceled"]),
            "AncestorListener" => (
                "AncestorEvent",
                &["ancestorAdded", "ancestorMoved", "ancestorRemoved"],
            ),
            "HyperlinkListener" => ("HyperlinkEvent", &["hyperlinkUpdate"]),
            "MenuListener" => (
                "MenuEvent",
                &["menuSelected", "menuDeselected", "menuCanceled"],
            ),
            "PopupMenuListener" => (
                "PopupMenuEvent",
                &[
                    "popupMenuWillBecomeVisible",
                    "popupMenuWillBecomeInvisible",
                    "popupMenuCanceled",
                ],
            ),
            "TreeExpansionListener" => ("TreeExpansionEvent", &["treeExpanded", "treeCollapsed"]),
            "TreeWillExpandListener" => (
                "TreeExpansionEvent",
                &["treeWillExpand", "treeWillCollapse"],
            ),
            "TreeSelectionListener" => ("TreeSelectionEvent", &["valueChanged"]),
            "TableColumnModelListener" => (
                "TableColumnModelEvent",
                &["columnAdded", "columnRemoved", "columnMoved"],
            ),
            "MouseInputListener" => ("", &[]),
            _ => return false,
        };
        f.access |= INTERFACE | ABSTRACT;
        if short == "MouseInputListener" {
            f.interfaces.extend([
                "java/awt/event/MouseListener".into(),
                "java/awt/event/MouseMotionListener".into(),
            ]);
        } else {
            f.interfaces.push("java/util/EventListener".into());
        }
        for &key in methods {
            f.declare_method(PUBLIC | ABSTRACT, key, &format!("(L{PREFIX}{event};)V"));
        }
        if short == "TableColumnModelListener" {
            f.declare_method(
                PUBLIC | ABSTRACT,
                "columnMarginChanged",
                "(Ljavax/swing/event/ChangeEvent;)V",
            );
            f.declare_method(
                PUBLIC | ABSTRACT,
                "columnSelectionChanged",
                "(Ljavax/swing/event/ListSelectionEvent;)V",
            );
        }
        return true;
    }
    match name {
        REGISTRY => {
            f.interfaces.push("java/io/Serializable".into());
            f.declare_field(PROTECTED | TRANSIENT | 0x40, "listenerList", OBJECTS);
            for (key, desc) in [
                ("<init>", "()V"),
                ("add", "(Ljava/lang/Class;Ljava/util/EventListener;)V"),
                ("remove", "(Ljava/lang/Class;Ljava/util/EventListener;)V"),
                ("getListenerList", "()[Ljava/lang/Object;"),
                (
                    "getListeners",
                    "(Ljava/lang/Class;)[Ljava/util/EventListener;",
                ),
                ("getListenerCount", "()I"),
                ("getListenerCount", "(Ljava/lang/Class;)I"),
                ("toString", "()Ljava/lang/String;"),
            ] {
                f.declare_method(a, key, desc);
            }
        }
        HYPER_KIND => {
            f.access |= FINAL;
            for key in ["ENTERED", "EXITED", "ACTIVATED"] {
                f.declare_field(PUBLIC | STATIC | FINAL, key, HYPER_DESC);
            }
            f.declare_field(PRIVATE, "typeString", "Ljava/lang/String;");
            f.declare_method(STATIC | NATIVE, "<clinit>", "()V");
            f.declare_method(a, "toString", "()Ljava/lang/String;");
        }
        _ if binding(name) => {
            f.super_class = Some(
                if name == ANCESTOR {
                    "java/awt/AWTEvent"
                } else {
                    "java/util/EventObject"
                }
                .into(),
            );
            let mut args = match name {
                ANCESTOR => "(Ljavax/swing/JComponent;I",
                TABLE_COLUMN => "(Ljavax/swing/table/TableColumnModel;",
                _ => "(Ljava/lang/Object;",
            }
            .to_string();
            for (i, &(prop, ty, key)) in fields(name).iter().enumerate() {
                if name == HYPER && i >= 2 {
                    f.declare_method(a, "<init>", &format!("{args})V"));
                }
                args.push_str(ty);
                f.declare_field(
                    match name {
                        HYPER => PRIVATE,
                        ANCESTOR => 0,
                        _ => PROTECTED,
                    },
                    prop,
                    ty,
                );
                if !key.is_empty() {
                    f.declare_method(a, key, &format!("(){ty}"));
                }
            }
            f.declare_method(a, "<init>", &format!("{args})V"));
            match name {
                CARET => {
                    f.access |= ABSTRACT;
                    for k in ["getDot", "getMark"] {
                        f.declare_method(PUBLIC | ABSTRACT, k, "()I");
                    }
                }
                ANCESTOR => f.declare_method(a, "getComponent", "()Ljavax/swing/JComponent;"),
                TREE_CHOICE => {
                    f.declare_method(a,"<init>","(Ljava/lang/Object;Ljavax/swing/tree/TreePath;ZLjavax/swing/tree/TreePath;Ljavax/swing/tree/TreePath;)V");
                    f.declare_method(a, "getPath", "()Ljavax/swing/tree/TreePath;");
                    for desc in ["()Z", "(I)Z", "(Ljavax/swing/tree/TreePath;)Z"] {
                        f.declare_method(a, "isAddedPath", desc);
                    }
                    f.declare_method(
                        a,
                        "cloneWithSource",
                        "(Ljava/lang/Object;)Ljava/lang/Object;",
                    );
                }
                _ => {}
            }
        }
        _ => return false,
    }
    true
}
