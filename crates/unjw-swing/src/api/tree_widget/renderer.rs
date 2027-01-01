use super::*;
pub mod paint;
pub const LABEL_RENDERER: &str = "javax/swing/tree/DefaultTreeCellRenderer";
pub const RENDERER_API: &str = "javax/swing/tree/TreeCellRenderer";
pub const RENDERER_TYPE: &str = "Ljavax/swing/tree/TreeCellRenderer;";
pub const READ_RENDERER: &str = "()Ljavax/swing/tree/TreeCellRenderer;";
pub const SET_RENDERER: &str = "(Ljavax/swing/tree/TreeCellRenderer;)V";
pub const RENDER: &str = "(Ljavax/swing/JTree;Ljava/lang/Object;ZZZIZ)Ljava/awt/Component;";
pub const TEXT: &str = "(Ljavax/swing/JTree;Ljava/lang/String;Z)V";
pub const CONFIGURE: &str = "(Ljavax/swing/JTree;Ljava/awt/Color;Ljavax/swing/Icon;Z)V";
pub const COLOR: &str = "Ljava/awt/Color;";
pub const PROPERTIES: [(&str, &str, &str, &str); 8] = [
    (
        "LeafIcon",
        "leafIcon",
        component::ICON_TYPE,
        "Tree.leafIcon",
    ),
    (
        "OpenIcon",
        "openIcon",
        component::ICON_TYPE,
        "Tree.openIcon",
    ),
    (
        "ClosedIcon",
        "closedIcon",
        component::ICON_TYPE,
        "Tree.closedIcon",
    ),
    (
        "TextSelectionColor",
        "textSelectionColor",
        COLOR,
        "Tree.selectionForeground",
    ),
    (
        "TextNonSelectionColor",
        "textNonSelectionColor",
        COLOR,
        "Tree.textForeground",
    ),
    (
        "BackgroundSelectionColor",
        "backgroundSelectionColor",
        COLOR,
        "Tree.selectionBackground",
    ),
    (
        "BackgroundNonSelectionColor",
        "backgroundNonSelectionColor",
        COLOR,
        "Tree.textBackground",
    ),
    (
        "BorderSelectionColor",
        "borderSelectionColor",
        COLOR,
        "Tree.selectionBorderColor",
    ),
];
pub(super) fn tree(f: &mut Definition) {
    f.declare_field(PROTECTED, "cellRenderer", RENDERER_TYPE);
    f.declare_method(PUBLIC | NATIVE, "getCellRenderer", READ_RENDERER);
    f.declare_method(PUBLIC | NATIVE, "setCellRenderer", SET_RENDERER);
}
pub(super) fn label(f: &mut Definition) {
    paint::declare(f);
    let a = PUBLIC | NATIVE;
    f.super_class = Some(component::LABEL.into());
    f.interfaces.push(RENDERER_API.into());
    f.declare_method(a, "<init>", "()V");
    f.declare_method(a, "updateUI", "()V");
    f.declare_method(a, "getTreeCellRendererComponent", RENDER);
    f.declare_method(PRIVATE | NATIVE, "setCellText", TEXT);
    f.declare_method(PRIVATE | NATIVE, "configureCell", CONFIGURE);
    f.declare_field(PRIVATE, "tree", TREE_TYPE);
    f.declare_field(PRIVATE, "inited", "Z");
    f.declare_field(PROTECTED, "selected", "Z");
    f.declare_field(PROTECTED, "hasFocus", "Z");
    for (suffix, name, ty, _) in PROPERTIES {
        f.declare_field(
            if ty == COLOR {
                PROTECTED
            } else {
                PROTECTED | TRANSIENT
            },
            name,
            ty,
        );
        f.declare_method(a, &format!("get{suffix}"), &format!("(){ty}"));
        f.declare_method(a, &format!("set{suffix}"), &format!("({ty})V"));
        if ty == component::ICON_TYPE {
            f.declare_method(a, &format!("getDefault{suffix}"), &format!("(){ty}"));
        }
    }
}
