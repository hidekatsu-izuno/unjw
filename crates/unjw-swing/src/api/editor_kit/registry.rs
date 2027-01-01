//! JEditorPane stores a prototype for each registered content type.
use super::*;
pub const REGISTER_NAME: &str = "(Ljava/lang/String;Ljava/lang/String;)V";
pub const REGISTER_LOADER: &str = "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/ClassLoader;)V";
pub const CLASS_NAME: &str = "(Ljava/lang/String;)Ljava/lang/String;";
pub const REGISTRIES: [&str; 3] = ["kitTypes", "kitLoaders", "kitPrototypes"];
pub const BUILTINS: [(&str, &str); 4] = [
    ("text/plain", "javax.swing.JEditorPane$PlainEditorKit"),
    ("text/html", "javax.swing.text.html.HTMLEditorKit"),
    ("text/rtf", "javax.swing.text.rtf.RTFEditorKit"),
    ("application/rtf", "javax.swing.text.rtf.RTFEditorKit"),
];
pub fn handles(name: &str) -> bool {
    matches!(
        name,
        "loadDefaultKitsIfNecessary"
            | "createEditorKitForContentType"
            | "getEditorKitClassNameForContentType"
            | "registerEditorKitForContentType"
            | "getEditorKitForContentType"
            | "setEditorKitForContentType"
    )
}
pub(super) fn declare(f: &mut Definition) {
    for name in REGISTRIES {
        f.declare_field(STATIC | PRIVATE, name, pane::HANDLERS_MAP);
    }
    f.declare_method(
        PRIVATE | STATIC | SYNCHRONIZED | NATIVE,
        "loadDefaultKitsIfNecessary",
        "()V",
    );
    for (key, desc) in [
        ("registerEditorKitForContentType", REGISTER_NAME),
        ("registerEditorKitForContentType", REGISTER_LOADER),
        ("getEditorKitClassNameForContentType", CLASS_NAME),
        ("createEditorKitForContentType", pane::FOR_TYPE),
    ] {
        f.declare_method(PUBLIC | STATIC | NATIVE, key, desc);
    }
}
