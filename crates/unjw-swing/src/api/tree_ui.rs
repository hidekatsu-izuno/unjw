pub mod actions;
pub mod appearance;
pub mod clipboard;
pub mod editor;
pub mod keys;
pub mod layout;
pub mod legs;
pub mod listeners;
pub mod metal;
pub mod mouse;
pub mod repost;
pub mod search;
pub mod state;
use super::*;
pub const UI: &str = "javax/swing/plaf/TreeUI";
pub const BASIC: &str = "javax/swing/plaf/basic/BasicTreeUI";
pub const METAL: &str = "javax/swing/plaf/metal/MetalTreeUI";
pub const SYNTH: &str = "javax/swing/plaf/synth/SynthTreeUI";
pub const GET_UI: &str = "()Ljavax/swing/plaf/TreeUI;";
pub const SET_UI: &str = "(Ljavax/swing/plaf/TreeUI;)V";
pub const INSTALL: &str = "(Ljavax/swing/JComponent;)V";
pub const PAINT: &str = "(Ljava/awt/Graphics;Ljavax/swing/JComponent;)V";
pub const SIZE: &str = "(Ljavax/swing/JComponent;)Ljava/awt/Dimension;";
pub const DRAW: &str =
    "(Ljava/awt/Graphics;Ljava/awt/Rectangle;Ljava/awt/Rectangle;Ljavax/swing/tree/TreePath;I)V";
pub const ROW_PAINT: &str = "(Ljava/awt/Graphics;Ljava/awt/Rectangle;Ljava/awt/Insets;Ljava/awt/Rectangle;Ljavax/swing/tree/TreePath;IZZZ)V";
pub const CONTROL: &str = "(Ljavax/swing/tree/TreePath;IZZZ)Z";
pub const PANE_TYPE: &str = "Ljavax/swing/CellRendererPane;";
pub fn binding(name: &str) -> bool {
    if super::synth_views::cells::binding(name) {
        return true;
    }
    if actions::accepts(name) || state::binding(name) {
        return true;
    }
    matches!(
        name,
        BASIC
            | METAL
            | metal::LISTENER
            | SYNTH
            | layout::NODE
            | listeners::FOCUS
            | listeners::MOVE
            | editor::HANDLER
            | keys::ACTIONS
            | mouse::HANDLER
            | clipboard::HANDLER
            | search::HANDLER
            | repost::HANDLER
    )
}
pub fn methods() -> &'static [(&'static str, &'static str)] {
    laf::delegate_methods(UI).unwrap()
}
pub fn route(key: &str) -> Option<&'static str> {
    methods().iter().find_map(|&(k, d)| (key == k).then_some(d))
}
pub fn tree_descriptor(d: &str) -> String {
    d.replacen(tree_widget::TREE_TYPE, "", 1)
}
pub(super) fn tree(f: &mut Definition) {
    let a = PUBLIC | NATIVE;
    editor::tree(f);
    search::tree(f);
    f.declare_method(
        a | FINAL | SYNTHETIC,
        "$tree$activeEditorComponent",
        repost::EDITOR,
    );
    f.declare_method(a, "getUI", GET_UI);
    f.declare_method(
        a | BRIDGE | SYNTHETIC,
        "getUI",
        "()Ljavax/swing/plaf/ComponentUI;",
    );
    f.declare_method(a, "setUI", SET_UI);
    f.declare_method(a, "updateUI", "()V");
    f.declare_field(PRIVATE, "updateInProgress", "Z");

    for &(k, d) in methods() {
        f.declare_method(
            a | SYNTHETIC | FINAL,
            &format!("$tree${k}"),
            &tree_descriptor(d),
        );
    }
}
pub(super) fn declare(f: &mut Definition, name: &str) {
    if super::synth_views::cells::binding(name) {
        return super::synth_views::cells::declare(f, name);
    }
    if actions::accepts(name) {
        return actions::declare(f, name);
    }
    if name == layout::NODE {
        return layout::declare(f, name);
    }
    if matches!(name, listeners::FOCUS | listeners::MOVE) {
        return listeners::declare(f, name);
    }
    if name == editor::HANDLER {
        return editor::declare(f, name);
    }
    if state::binding(name) {
        return state::declare(f, name);
    }
    if name == repost::HANDLER {
        return repost::handler(f);
    }
    if name == search::HANDLER {
        return search::handler(f);
    }
    if name == clipboard::HANDLER {
        return clipboard::declare(f);
    }
    if name == mouse::HANDLER {
        return mouse::handler(f);
    }
    if name == keys::ACTIONS {
        return keys::declare(f);
    }
    if name == metal::LISTENER {
        return metal::declare(f, name);
    }
    laf::declare(f, name);
    if name == METAL {
        metal::declare(f, name);
    }
    let a = PUBLIC | NATIVE;
    f.declare_method(a | STATIC, "createUI", laf::GET_UI);
    if name == SYNTH {
        super::synth_views::extend(f, name);
    }
    if name != BASIC {
        return;
    }
    appearance::declare(f);
    layout::declare(f, name);
    legs::declare(f);
    listeners::declare(f, name);
    editor::declare(f, name);
    state::declare(f, name);
    search::basic(f);
    f.declare_method(PRIVATE | NATIVE, "forwardToEditor", mouse::CALLBACK);
    mouse::basic(f);
    keys::methods(f);
    f.declare_field(PROTECTED, "tree", tree_widget::TREE_TYPE);
    f.declare_field(PROTECTED, "rendererPane", PANE_TYPE);
    for &(k, d) in methods() {
        f.declare_method(a, k, d);
    }
    for (k, d) in [
        ("installUI", INSTALL),
        ("uninstallUI", INSTALL),
        ("paint", PAINT),
        ("getPreferredSize", SIZE),
        (
            "getPreferredSize",
            "(Ljavax/swing/JComponent;Z)Ljava/awt/Dimension;",
        ),
        ("getMinimumSize", SIZE),
        ("getMaximumSize", SIZE),
    ] {
        f.declare_method(a, k, d);
    }
    for (key, suffix) in [
        ("leftChildIndent", "LeftChildIndent"),
        ("rightChildIndent", "RightChildIndent"),
    ] {
        f.declare_field(PROTECTED, key, "I");
        f.declare_method(a, &format!("get{suffix}"), "()I");
        f.declare_method(a, &format!("set{suffix}"), "(I)V");
    }
    f.declare_field(PROTECTED, "totalChildIndent", "I");
    f.declare_method(PROTECTED | NATIVE, "getRowX", "(II)I");
    for k in ["installDefaults", "uninstallDefaults"] {
        f.declare_method(PROTECTED | NATIVE, k, "()V");
    }
    for k in ["paintRow", "paintExpandControl"] {
        f.declare_method(PROTECTED | NATIVE, k, ROW_PAINT);
    }
    for (k, suffix) in [
        ("expandedIcon", "ExpandedIcon"),
        ("collapsedIcon", "CollapsedIcon"),
    ] {
        f.declare_field(PROTECTED, k, component::ICON_TYPE);
        f.declare_method(a, &format!("get{suffix}"), "()Ljavax/swing/Icon;");
        f.declare_method(a, &format!("set{suffix}"), "(Ljavax/swing/Icon;)V");
    }
    f.declare_method(PROTECTED | NATIVE, "shouldPaintExpandControl", CONTROL);
    f.declare_method(PRIVATE | NATIVE, "drawRow", DRAW);
}
