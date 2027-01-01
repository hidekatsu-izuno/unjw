//! Internal Swing contracts shared by text documents, frames and print jobs.
use super::*;
const VOLATILE: u16 = 0x0040;
pub const COUNTING: &str = "javax/swing/internal/text/CountingPrintable";
pub const LOCK: &str = "javax/swing/internal/text/UndoableEditLockSupport";
pub const TAGGED: &str = "javax/swing/internal/text/html/FrameEditorPaneTag";
pub const STATUS: &str = "javax/swing/internal/PrintingStatus";
pub const NOTIFY: &str = "javax/swing/internal/PrintingStatus$NotificationPrintable";
pub const COMPOUND_PRINT: &str = "javax/swing/internal/text/CompoundPrintable";
pub const BASE: &str = "java/awt/print/Printable";
pub const PRINT_TYPE: &str = "Ljava/awt/print/Printable;";
pub const STATUS_TYPE: &str = "Ljavax/swing/internal/PrintingStatus;";
pub const COMPONENT_TYPE: &str = "Ljava/awt/Component;";
pub const STATUS_INIT: &str = "(Ljava/awt/Component;Ljava/awt/print/PrinterJob;)V";
pub const CREATE: &str =
    "(Ljava/awt/Component;Ljava/awt/print/PrinterJob;)Ljavax/swing/internal/PrintingStatus;";
pub const NOTIFY_INIT: &str = "(Ljavax/swing/internal/PrintingStatus;Ljava/awt/print/Printable;)V";
pub const NOTIFICATION: &str = "(Ljava/awt/print/Printable;)Ljava/awt/print/Printable;";
pub const MAKE: &str = "(Ljavax/swing/text/JTextComponent;Ljava/text/MessageFormat;Ljava/text/MessageFormat;)Ljava/awt/print/Printable;";
pub const COLLECT: &str =
    "(Ljava/awt/Container;Ljava/util/Vector;Ljava/text/MessageFormat;Ljava/text/MessageFormat;)V";
pub const LIST_INIT: &str = "(Ljava/util/List;)V";
pub const VECTOR_TYPE: &str = "Ljava/util/Vector;";
pub fn binding(n: &str) -> bool {
    matches!(
        n,
        COUNTING | LOCK | TAGGED | STATUS | NOTIFY | COMPOUND_PRINT
    )
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    if matches!(n, COUNTING | LOCK | TAGGED) {
        f.access |= ABSTRACT | INTERFACE;
    }
    match n {
        COUNTING => {
            f.interfaces.push(BASE.into());
            f.declare_method(PUBLIC | ABSTRACT, "getNumberOfPages", "()I");
        }
        LOCK => {
            f.interfaces.push(undo::EDIT.into());
            for k in ["lockEdit", "unlockEdit"] {
                f.declare_method(PUBLIC | ABSTRACT, k, "()V");
            }
        }
        TAGGED => {}
        STATUS => {
            f.declare_field(PRIVATE | FINAL, "job", JOB_TYPE);
            f.declare_field(PRIVATE | FINAL, "parent", COMPONENT_TYPE);
            f.declare_field(PRIVATE | VOLATILE, "aborted", "Z");
            f.declare_field(PRIVATE, "page", "I");
            f.declare_method(PROTECTED | NATIVE, "<init>", STATUS_INIT);
            f.declare_method(a | STATIC, "createPrintingStatus", CREATE);
            f.declare_method(a, "createNotificationPrintable", NOTIFICATION);
            f.declare_method(a, "isAborted", "()Z");
            f.declare_method(a, "showModal", "(Z)V");
            f.declare_method(a, "dispose", "()V");
            f.declare_method(NATIVE, "updateStatus", "(I)V");
            f.declare_method(STATIC | NATIVE, "getInt", "(Ljava/lang/Object;I)I");
        }
        NOTIFY => {
            f.access = 0;
            f.interfaces.push(BASE.into());
            f.declare_field(FINAL, "this$0", STATUS_TYPE);
            f.declare_field(PRIVATE | FINAL, "printDelegatee", PRINT_TYPE);
            f.declare_method(a, "<init>", NOTIFY_INIT);
            f.declare_method(a, "print", views::printing::PRINT_PAGE);
        }
        COMPOUND_PRINT => {
            f.access = 0;
            f.interfaces.push(COUNTING.into());
            f.declare_field(PRIVATE | FINAL, "printables", VECTOR_TYPE);
            f.declare_field(PRIVATE, "offset", "I");
            f.declare_method(a, "<init>", LIST_INIT);
            f.declare_method(a, "getNumberOfPages", "()I");
            f.declare_method(a, "print", views::printing::PRINT_PAGE);
        }
        PRINTABLE => {
            f.interfaces.push(COUNTING.into());
            f.declare_field(PRIVATE, "pageCount", "I");
            f.declare_method(a, "getNumberOfPages", "()I");
            f.declare_method(a | STATIC, "getPrintable", MAKE);
            f.declare_method(PRIVATE | STATIC | NATIVE, "collectFrames", COLLECT);
        }
        _ => unreachable!(),
    }
}
