//! Private renderer, editor and icon objects returned to the application.
use super::*;
pub const LIST_CELL: &str = "javax/swing/plaf/synth/SynthListUI$SynthListCellRenderer";
pub const TREE_CELL: &str = "javax/swing/plaf/synth/SynthTreeUI$SynthTreeCellRenderer";
pub const EDITOR: &str = "javax/swing/plaf/synth/SynthTreeUI$SynthTreeCellEditor";
pub const FIELD: &str = "javax/swing/plaf/synth/SynthTreeUI$SynthTreeCellEditor$1";
pub const ICON: &str = "javax/swing/plaf/synth/SynthTreeUI$IconWrapper";
pub const OWNER: &str = "Ljavax/swing/plaf/synth/SynthTreeUI;";
pub const WRAP: &str = "(Ljavax/swing/plaf/synth/SynthTreeUI;Ljavax/swing/Icon;)V";
pub fn binding(n: &str) -> bool {
    matches!(n, LIST_CELL | TREE_CELL | EDITOR | FIELD | ICON)
}
pub fn parent(n: &str) -> &'static str {
    match n {
        LIST_CELL => jlist::RESOURCE,
        TREE_CELL => tree_widget::renderer::LABEL_RENDERER,
        EDITOR => tree_widget::default_editor::DEFAULT_EDITOR,
        FIELD => text::INPUT,
        _ => "java/lang/Object",
    }
}
pub(in crate::api) fn declare(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    f.super_class = Some(parent(n).into());
    match n {
        ICON => {
            f.interfaces.push("javax/swing/plaf/synth/SynthIcon".into());
            f.declare_field(FINAL | SYNTHETIC, "this$0", OWNER);
            f.declare_field(FINAL, "iconType", component::ICON_TYPE);
            f.declare_method(a, "<init>", WRAP);
            for k in ["getIconWidth", "getIconHeight"] {
                f.declare_method(a, k, "(Ljavax/swing/plaf/synth/SynthContext;)I");
            }
            f.declare_method(a, "paintIcon", t::PAINT_BOUNDARY);
        }
        EDITOR => {
            f.declare_method(a, "<init>", tree_widget::default_editor::INIT);
            f.declare_method(
                PROTECTED | NATIVE,
                "createTreeCellEditor",
                tree_widget::editing::READ_EDITOR,
            );
        }
        _ => {
            if n == TREE_CELL {
                f.interfaces.push(resources::RESOURCE.into());
            }
            f.declare_method(a, "<init>", "()V");
            f.declare_method(a, "getName", "()Ljava/lang/String;");
        }
    }
}
