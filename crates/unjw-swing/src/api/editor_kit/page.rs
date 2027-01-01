//! URL navigation and stream loading for editor panes.
use super::*;
pub const URL: &str = "java/net/URL";
pub const SET_PAGE: &str = "(Ljava/net/URL;)V";
pub const GET_PAGE: &str = "()Ljava/net/URL;";
pub const STREAM: &str = "(Ljava/net/URL;)Ljava/io/InputStream;";
pub const READ_STREAM: &str = "(Ljava/io/InputStream;Ljava/lang/Object;)V";
pub const LOAD: &str = "(Ljava/io/InputStream;Ljavax/swing/text/Document;)V";
pub const CONNECTION: &str = "Ljava/net/URLConnection;";
pub const SIZE: [(&str, &str); 3] = [
    ("getPreferredSize", "()Ljava/awt/Dimension;"),
    ("getScrollableTracksViewportWidth", "()Z"),
    ("getScrollableTracksViewportHeight", "()Z"),
];
pub fn handles(k: &str, d: &str) -> bool {
    SIZE.contains(&(k, d))
        || matches!(
            k,
            "firePageChange"
                | "setCharsetFromContentTypeParameters"
                | "initializeModel"
                | "getStream"
                | "read"
                | "getPage"
                | "setPage"
                | "scrollToReference"
        )
        || k == "<init>" && matches!(d, SET_PAGE | pane::SINGLE)
}
pub(super) fn declare(f: &mut Definition) {
    let a = PUBLIC | NATIVE;
    f.declare_method(NATIVE, "firePageChange", worker::CHANGE);
    for (key, ty) in SIZE {
        f.declare_method(a, key, ty);
    }
    for d in [SET_PAGE, pane::SINGLE] {
        f.declare_method(a, "<init>", d);
        f.declare_method(a, "setPage", d);
    }
    f.declare_method(
        PRIVATE | NATIVE,
        "setCharsetFromContentTypeParameters",
        pane::SINGLE,
    );
    f.declare_method(a, "getPage", GET_PAGE);
    f.declare_method(a, "scrollToReference", pane::SINGLE);
    f.declare_method(PROTECTED | NATIVE, "getStream", STREAM);
    f.declare_method(a, "read", READ_STREAM);
    f.declare_method(NATIVE, "read", LOAD);
    f.declare_field(PRIVATE, "pageLoader", TASK);
    f.declare_method(NATIVE, "initializeModel", MODEL);
    f.declare_field(PRIVATE, "pageConnection", CONNECTION);
}

pub const LOADER: &str = "javax/swing/JEditorPane$PageLoader";
pub const INSTALL: &str = "javax/swing/JEditorPane$InstallPage";
pub const TASK: &str = "Ljavax/swing/JEditorPane$PageLoader;";
pub const MODEL: &str = "(Ljava/net/URL;)Ljavax/swing/text/Document;";
pub const FIELDS: [(&str, &str); 5] = [
    ("pane", "Ljavax/swing/JEditorPane;"),
    ("old", "Ljava/net/URL;"),
    ("page", "Ljava/net/URL;"),
    ("doc", "Ljavax/swing/text/Document;"),
    ("in", "Ljava/io/InputStream;"),
];
pub(super) fn declare_task(f: &mut Definition, n: &str) {
    f.access = FINAL;
    f.declare_method(NATIVE, "<init>", "()V");
    if n == INSTALL {
        f.interfaces.push("java/lang/Runnable".into());
        f.declare_field(0, "task", TASK);
        f.declare_method(PUBLIC | NATIVE, "run", "()V");
    } else {
        f.super_class = Some(worker::WORKER.into());
        for (key, ty) in FIELDS {
            f.declare_field(0, key, ty);
        }
        f.declare_field(0, "loaded", "Z");
        f.declare_method(PROTECTED | NATIVE, "doInBackground", worker::OBJ);
        f.declare_method(PROTECTED | NATIVE, "done", "()V");
    }
}
