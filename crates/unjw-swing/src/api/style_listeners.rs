//! A document subscribes to named styles only while it has document listeners.
use super::*;
pub const WATCH: &str = "javax/swing/text/DefaultStyledDocument$StyleChangeHandler";
pub const WATCH_REF: &str = "Ljavax/swing/text/DefaultStyledDocument$StyleChangeHandler;";
pub const WEAK_REF: &str = "Ljava/lang/ref/WeakReference;";
pub const VECTOR_REF: &str = "Ljava/util/Vector;";
pub const SUBSCRIBE: &str = "(Ljavax/swing/event/DocumentListener;)V";
pub const STYLE_CHANGED: &str = "(Ljavax/swing/text/Style;)V";
pub const STATE: &str = "(Ljavax/swing/event/ChangeEvent;)V";
pub const LISTEN: &str = "(Ljavax/swing/event/ChangeListener;)V";
pub fn handles(n: &str, k: &str) -> bool {
    n == WATCH
        || n == styled::DOC
            && matches!(
                k,
                "addDocumentListener"
                    | "removeDocumentListener"
                    | "styleChanged"
                    | "observeStyles"
                    | "dispatchStyleChange"
            )
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    if n == WATCH {
        f.interfaces.push("javax/swing/event/ChangeListener".into());
        f.interfaces.push("java/lang/Runnable".into());
        f.declare_field(0, "owner", WEAK_REF);
        f.declare_field(0, "context", "Z");
        f.declare_method(PUBLIC | NATIVE, "stateChanged", STATE);
        f.declare_method(PUBLIC | NATIVE, "run", "()V");
    } else {
        f.declare_field(TRANSIENT, "listeningStyles", VECTOR_REF);
        for name in ["styleWatch", "contextWatch"] {
            f.declare_field(TRANSIENT, name, WATCH_REF);
        }
        f.declare_field(TRANSIENT, "stylePending", "Z");
        for k in ["addDocumentListener", "removeDocumentListener"] {
            f.declare_method(PUBLIC | NATIVE, k, SUBSCRIBE);
        }
        f.declare_method(PROTECTED | NATIVE, "styleChanged", STYLE_CHANGED);
        f.declare_method(NATIVE, "observeStyles", "(Z)V");
        f.declare_method(NATIVE, "dispatchStyleChange", "()V");
    }
}
