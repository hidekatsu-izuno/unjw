//! JEditorPane publishes the HyperlinkEvent types declared in events.
use super::*;
pub const LISTENER: &str = "javax/swing/event/HyperlinkListener";
const METHOD: &[(&str, &str)] = &[
    (
        "addHyperlinkListener",
        "(Ljavax/swing/event/HyperlinkListener;)V",
    ),
    (
        "removeHyperlinkListener",
        "(Ljavax/swing/event/HyperlinkListener;)V",
    ),
    (
        "getHyperlinkListeners",
        "()[Ljavax/swing/event/HyperlinkListener;",
    ),
    (
        "fireHyperlinkUpdate",
        "(Ljavax/swing/event/HyperlinkEvent;)V",
    ),
];

pub fn handles(owner: &str, key: &str) -> bool {
    owner == editor_kit::PANE && METHOD.iter().any(|&(name, _)| name == key)
}
pub(crate) fn declare(f: &mut Definition) {
    for &(key, desc) in METHOD {
        let access = PUBLIC
            | NATIVE
            | if key == "fireHyperlinkUpdate" {
                0
            } else {
                SYNCHRONIZED
            };
        f.declare_method(access, key, desc);
    }
}
