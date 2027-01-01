//! HTML editing hooks called by styled documents and editor kit actions.
use super::*;
use element_buffer as b;
pub const INPUT: &str = "(Ljavax/swing/text/Element;Ljavax/swing/text/MutableAttributeSet;)V";
const DOC: &[(&str, &str)] = &[
    ("create", b::FROM_SPECS),
    ("insert", b::INSERT_SPECS),
    ("createRunRoot", b::ROOT),
    ("createDefaultRoot", b::ROOT),
    ("createLeafElement", b::MAKE_LEAF),
    ("createBranchElement", b::MAKE_BRANCH),
    ("fireChangedUpdate", "(Ljavax/swing/event/DocumentEvent;)V"),
    (
        "fireUndoableEditUpdate",
        "(Ljavax/swing/event/UndoableEditEvent;)V",
    ),
    ("insertUpdate", text::INSERT_UPDATE),
    ("setParagraphAttributes", styled::SET_ATTR),
];
const KIT: &[(&str, &str)] = &[
    ("clone", "()Ljava/lang/Object;"),
    ("getInputAttributes", editor_kit::INPUT),
    ("createInputAttributes", INPUT),
];
fn methods(n: &str) -> &'static [(&'static str, &'static str)] {
    match n {
        html_kit::KIT => KIT,
        html_kit::DOC => DOC,
        _ => &[],
    }
}
pub fn handles(n: &str, k: &str) -> bool {
    methods(n).iter().any(|&(key, _)| key == k)
}
pub(super) fn extend(f: &mut Definition, n: &str) {
    if n == html_kit::KIT {
        f.declare_field(PRIVATE, "input", editor_kit::INPUT_SET);
    }
    for &(key, desc) in methods(n) {
        let access = if matches!(
            key,
            "clone" | "getInputAttributes" | "setParagraphAttributes"
        ) {
            PUBLIC
        } else {
            PROTECTED
        };
        f.declare_method(
            access | NATIVE | if key == "createRunRoot" { 0x1000 } else { 0 },
            key,
            desc,
        );
    }
}
