//! BasicDirectoryModel and the two BasicFileChooserUI selection adapters.
use super::*;
pub const MODEL: &str = "javax/swing/plaf/basic/BasicDirectoryModel";
pub const MODEL_TYPE: &str = "Ljavax/swing/plaf/basic/BasicDirectoryModel;";
pub const UPDATE: &str = "javax/swing/plaf/basic/BasicDirectoryModel$DoChangeContents";
pub const LOADER: &str = "javax/swing/plaf/basic/BasicDirectoryModel$FilesLoader";
pub const TASK: &str = "Ljavax/swing/plaf/basic/BasicDirectoryModel$FilesLoader;";
pub const ORDER: &str = "javax/swing/plaf/basic/BasicDirectoryModel$FileOrder";
pub const DOUBLE: &str = "javax/swing/plaf/basic/BasicFileChooserUI$DoubleClickListener";
pub const SELECT: &str = "javax/swing/plaf/basic/BasicFileChooserUI$SelectionListener";
pub const UI_TYPE: &str = "Ljavax/swing/plaf/basic/BasicFileChooserUI;";
pub const CLICK_INIT: &str = "(Ljavax/swing/plaf/basic/BasicFileChooserUI;Ljavax/swing/JList;)V";
pub const GET_MODEL: &str = "()Ljavax/swing/plaf/basic/BasicDirectoryModel;";
pub const SUPPORT: &str = "Ljava/beans/PropertyChangeSupport;";
pub const VECTOR: &str = "()Ljava/util/Vector;";
pub const VECTOR_ARG: &str = "(Ljava/util/Vector;)V";
pub const DONE: &str = "(Ljavax/swing/plaf/basic/BasicDirectoryModel$FilesLoader;)V";
pub const COMPARE: &str = "(Ljava/lang/Object;Ljava/lang/Object;)I";
pub const TWO_FILES: &str = "(Ljava/io/File;Ljava/io/File;)Z";
pub const CHANGE: &str = "(Ljava/beans/PropertyChangeEvent;)V";
pub const PROP_LIST: &str = "()[Ljava/beans/PropertyChangeListener;";
pub const CLICK: &str =
    "(Ljavax/swing/JFileChooser;Ljavax/swing/JList;)Ljava/awt/event/MouseListener;";
pub const SELECTION: &str = "(Ljavax/swing/JFileChooser;)Ljavax/swing/event/ListSelectionListener;";
pub const MOUSE_EVENT: &str = "(Ljava/awt/event/MouseEvent;)V";
pub fn binding(n: &str) -> bool {
    matches!(n, MODEL | LOADER | UPDATE | ORDER | DOUBLE | SELECT)
}
pub fn handles(n: &str, k: &str) -> bool {
    binding(n)
        || n == BASIC
            && matches!(
                k,
                "createModel"
                    | "getModel"
                    | "createDoubleClickListener"
                    | "createListSelectionListener"
            )
}
pub(super) fn declare(f: &mut Definition, n: &str) -> bool {
    let a = PUBLIC | NATIVE;
    let p = PROTECTED | NATIVE;
    match n {
        BASIC => {
            f.declare_field(PRIVATE, "model", MODEL_TYPE);
            f.declare_method(p, "createModel", "()V");
            f.declare_method(a, "getModel", GET_MODEL);
            f.declare_method(p, "createDoubleClickListener", CLICK);
            f.declare_method(a, "createListSelectionListener", SELECTION);
            return false;
        }
        ORDER => {
            f.interfaces.push("java/util/Comparator".into());
            f.declare_method(NATIVE, "<init>", "()V");
            f.declare_method(a, "compare", COMPARE);
        }
        UPDATE => {
            f.access = FINAL;
            f.interfaces.push("java/lang/Runnable".into());
            f.declare_field(0, "model", MODEL_TYPE);
            f.declare_field(0, "loader", TASK);
            f.declare_method(a, "run", "()V");
        }
        LOADER => {
            f.super_class = Some(worker::WORKER.into());
            for (key, desc) in [
                ("model", MODEL_TYPE),
                ("view", FS_TYPE),
                ("current", FILE_TYPE),
                ("hiding", "Z"),
                ("filesEnabled", "Z"),
                ("result", LIST),
            ] {
                f.declare_field(0, key, desc);
            }
            f.declare_method(NATIVE, "<init>", "()V");
            f.declare_method(p, "doInBackground", worker::OBJ);
            f.declare_method(PRIVATE | NATIVE, "loadFiles", "()V");
        }
        MODEL => {
            f.super_class = Some(list::BASE.into());
            f.interfaces
                .push("java/beans/PropertyChangeListener".into());
            f.declare_field(FINAL, "filechooser", CHOOSER_TYPE);
            for (key, ty) in [
                ("fileCache", LIST),
                ("files", LIST),
                ("directories", LIST),
                ("loader", TASK),
                ("changeSupport", SUPPORT),
                ("busy", "Z"),
            ] {
                f.declare_field(PRIVATE, key, ty);
            }
            for (k, d) in [
                ("<init>", CHOOSER_ARG),
                ("getSize", "()I"),
                ("contains", "(Ljava/lang/Object;)Z"),
                ("indexOf", "(Ljava/lang/Object;)I"),
                ("getElementAt", "(I)Ljava/lang/Object;"),
                ("renameFile", TWO_FILES),
                ("getDirectories", VECTOR),
                ("getFiles", VECTOR),
                ("invalidateFileCache", "()V"),
                ("validateFileCache", "()V"),
                ("fireContentsChanged", "()V"),
                ("intervalAdded", "(Ljavax/swing/event/ListDataEvent;)V"),
                ("intervalRemoved", "(Ljavax/swing/event/ListDataEvent;)V"),
                ("propertyChange", CHANGE),
                ("addPropertyChangeListener", worker::LISTEN),
                ("removePropertyChangeListener", worker::LISTEN),
                ("getPropertyChangeListeners", PROP_LIST),
            ] {
                f.declare_method(a, k, d);
            }
            for (k, d) in [
                ("firePropertyChange", worker::CHANGE),
                ("lt", TWO_FILES),
                ("sort", VECTOR_ARG),
            ] {
                f.declare_method(p, k, d);
            }
            f.declare_method(NATIVE, "postUpdate", DONE);
            f.declare_method(NATIVE, "finish", DONE);
            f.declare_method(PRIVATE | NATIVE, "replaceContents", VECTOR_ARG);
            f.declare_method(PRIVATE | STATIC | NATIVE, "sameEntry", TWO_FILES);
            f.declare_method(PRIVATE | NATIVE, "setBusy", "(Z)V");
        }
        DOUBLE | SELECT => {
            f.declare_field(FINAL | SYNTHETIC, "this$0", UI_TYPE);
            if n == DOUBLE {
                f.super_class = Some("java/awt/event/MouseAdapter".into());
                f.declare_field(FINAL, "list", jlist::LTYPE);
                f.declare_method(a, "<init>", CLICK_INIT);
                for k in ["mouseClicked", "mouseEntered"] {
                    f.declare_method(a, k, MOUSE_EVENT);
                }
            } else {
                f.interfaces.push(selection::SELECTION_LISTENER.into());
                f.declare_method(p, "<init>", UI_ARG);
                f.declare_method(a, "valueChanged", selection::CHANGED_DESC);
            }
        }
        _ => return false,
    }
    true
}
