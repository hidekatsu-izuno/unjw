use super::editing::{EDITOR_API, EDITOR_TYPE, READ_EDITOR};
use super::*;
pub const DEFAULT_EDITOR: &str = "javax/swing/tree/DefaultTreeCellEditor";
pub const TEXT_FIELD: &str = "javax/swing/tree/DefaultTreeCellEditor$DefaultTextField";
pub const CONTAINER: &str = "javax/swing/tree/DefaultTreeCellEditor$EditorContainer";
pub const OUTER: &str = "Ljavax/swing/tree/DefaultTreeCellEditor;";
pub const INIT_CONTAINER: &str = "(Ljavax/swing/tree/DefaultTreeCellEditor;)V";
pub const INIT_TEXT: &str =
    "(Ljavax/swing/tree/DefaultTreeCellEditor;Ljavax/swing/border/Border;)V";
pub const INIT: &str = "(Ljavax/swing/JTree;Ljavax/swing/tree/DefaultTreeCellRenderer;)V";
pub const WITH_EDITOR: &str = "(Ljavax/swing/JTree;Ljavax/swing/tree/DefaultTreeCellRenderer;Ljavax/swing/tree/TreeCellEditor;)V";
pub const RENDERER_CLASS: &str = "Ljavax/swing/tree/DefaultTreeCellRenderer;";
pub const SET_TREE: &str = "(Ljavax/swing/JTree;)V";
pub const OFFSET: &str = "(Ljavax/swing/JTree;Ljava/lang/Object;ZZZI)V";
pub const READ_CONTAINER: &str = "()Ljava/awt/Container;";
pub const CONTAINER_TYPE: &str = "Ljava/awt/Container;";
pub const COMPONENT_TYPE: &str = "Ljava/awt/Component;";
pub const FONT: &str = "Ljava/awt/Font;";
pub const BORDER: &str = "Ljavax/swing/border/Border;";
pub const EDIT_LISTEN: &str = "(Ljavax/swing/event/CellEditorListener;)V";
pub const LISTENERS: &str = "()[Ljavax/swing/event/CellEditorListener;";
pub const SIZE: &str = "()Ljava/awt/Dimension;";
pub fn binding(name: &str) -> bool {
    matches!(name, DEFAULT_EDITOR | TEXT_FIELD | CONTAINER)
}
pub(super) fn declare(f: &mut Definition, name: &str) {
    let a = PUBLIC | NATIVE;
    if name != DEFAULT_EDITOR {
        f.declare_field(FINAL, "owner", OUTER);
        f.declare_method(a, "getPreferredSize", SIZE);
        if name == CONTAINER {
            f.super_class = Some("java/awt/Container".into());
            f.declare_method(a, "<init>", INIT_CONTAINER);
            f.declare_method(a, "EditorContainer", "()V");
            f.declare_method(a, "doLayout", "()V");
            f.declare_method(a, "paint", "(Ljava/awt/Graphics;)V");
        } else {
            f.super_class = Some(text::INPUT.into());
            f.declare_field(PROTECTED, "border", BORDER);
            f.declare_method(a, "getFont", "()Ljava/awt/Font;");
            f.declare_method(a, "<init>", INIT_TEXT);
            f.declare_method(a, "setBorder", "(Ljavax/swing/border/Border;)V");
            f.declare_method(a, "getBorder", "()Ljavax/swing/border/Border;");
        }
        return;
    }
    f.interfaces.extend([
        button::ACTION_LISTENER.into(),
        EDITOR_API.into(),
        PATH_LISTENER.into(),
    ]);
    for (k, ty) in [
        ("realEditor", EDITOR_TYPE),
        ("renderer", RENDERER_CLASS),
        ("editingContainer", CONTAINER_TYPE),
        ("canEdit", "Z"),
        ("borderSelectionColor", renderer::COLOR),
        ("font", FONT),
    ] {
        f.declare_field(PROTECTED, k, ty);
    }
    for (k, ty) in [
        ("editingComponent", COMPONENT_TYPE),
        ("tree", TREE_TYPE),
        ("lastPath", path::PATH_TYPE),
        ("offset", "I"),
        ("lastRow", "I"),
        ("timer", timer::TIMER_TYPE),
        ("editingIcon", component::ICON_TYPE),
    ] {
        f.declare_field(PROTECTED | TRANSIENT, k, ty);
    }
    for (k, d) in [
        ("<init>", INIT),
        ("<init>", WITH_EDITOR),
        ("setBorderSelectionColor", "(Ljava/awt/Color;)V"),
        ("getBorderSelectionColor", "()Ljava/awt/Color;"),
        ("setFont", "(Ljava/awt/Font;)V"),
        ("getFont", "()Ljava/awt/Font;"),
        ("getTreeCellEditorComponent", editor::FROM_TREE),
        ("getCellEditorValue", editor::READ_VALUE),
        ("isCellEditable", editor::ON_EVENT),
        ("shouldSelectCell", editor::ON_EVENT),
        ("stopCellEditing", "()Z"),
        ("cancelCellEditing", "()V"),
        ("addCellEditorListener", EDIT_LISTEN),
        ("removeCellEditorListener", EDIT_LISTEN),
        ("getCellEditorListeners", LISTENERS),
        ("valueChanged", FIRE),
        ("actionPerformed", button::ACTION_DESC),
    ] {
        f.declare_method(a, k, d);
    }
    for (k, d) in [
        ("setTree", SET_TREE),
        ("startEditingTimer", "()V"),
        ("shouldStartEditingTimer", editor::ON_EVENT),
        ("canEditImmediately", editor::ON_EVENT),
        ("inHitRegion", "(II)Z"),
        ("determineOffset", OFFSET),
        ("prepareForEditing", "()V"),
        ("createContainer", READ_CONTAINER),
        ("createTreeCellEditor", READ_EDITOR),
    ] {
        f.declare_method(PROTECTED | NATIVE, k, d);
    }
    f.declare_method(PRIVATE | NATIVE, "cleanupAfterEditing", "()V");
    f.declare_method(PRIVATE | NATIVE, "stopEditingTimer", "()V");
}
