//! Text component I/O and dispatch to the installed TextUI.
use super::*;
const METHODS: &[(&str, &str)] = &[
    ("read", "(Ljava/io/Reader;Ljava/lang/Object;)V"),
    ("write", "(Ljava/io/Writer;)V"),
    (
        "getToolTipText",
        "(Ljava/awt/event/MouseEvent;)Ljava/lang/String;",
    ),
    ("viewToModel2D", "(Ljava/awt/geom/Point2D;)I"),
    (
        "setComponentOrientation",
        "(Ljava/awt/ComponentOrientation;)V",
    ),
    ("updateUI", "()V"),
    ("removeNotify", "()V"),
    ("paramString", "()Ljava/lang/String;"),
];
pub fn handles(n: &str, k: &str) -> bool {
    n == text::TEXT_COMPONENT && METHODS.iter().any(|p| p.0 == k)
}
pub(super) fn component(f: &mut Definition) {
    for &(key, desc) in METHODS {
        let access = if key == "paramString" {
            PROTECTED
        } else {
            PUBLIC
        };
        f.declare_method(access | NATIVE, key, desc);
    }
}
