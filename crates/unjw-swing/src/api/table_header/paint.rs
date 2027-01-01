//! Table header delegates and renderer-specific callbacks.
use super::*;
pub mod arrow;
pub const ACTIONS: &str = "javax/swing/plaf/basic/BasicTableHeaderUI$Actions";
pub const KEY_CTOR: &str = "(Ljava/lang/String;I)V";
pub const SYNTH_RENDERER: &str = "javax/swing/plaf/synth/SynthTableHeaderUI$HeaderRenderer";
pub const RENDERER_PANE: &str = "Ljavax/swing/CellRendererPane;";
pub const INSTALL: &str = "(Ljavax/swing/JComponent;)V";
pub const PAINT: &str = "(Ljava/awt/Graphics;Ljavax/swing/JComponent;)V";
pub const SIZE: &str = "(Ljavax/swing/JComponent;)Ljava/awt/Dimension;";
pub const BASELINE: &str = "(Ljavax/swing/JComponent;II)I";
pub const DRAW: &str = "(Ljava/awt/Graphics;IIIII)V";
pub const RENDER_COLUMN: &str = "(I)Ljava/awt/Component;";
pub const TITLE: &str = "(Ljavax/swing/table/TableColumn;)Z";
pub const SORT_ORDER: &str = "(Ljavax/swing/JTable;I)Ljavax/swing/SortOrder;";
pub fn binding(name: &str) -> bool {
    arrow::binding(name) || matches!(name, BASIC | SYNTH | SYNTH_RENDERER | ACTIONS)
}
pub(in super::super) fn declare(f: &mut Definition, name: &str) {
    if arrow::binding(name) {
        return arrow::declare(f, name);
    }
    let a = PUBLIC | NATIVE;
    if name == ACTIONS {
        f.super_class = Some(action::ACTION.into());
        f.declare_field(PRIVATE, "command", "I");
        f.declare_method(a, "<init>", KEY_CTOR);
        f.declare_method(a, "actionPerformed", button::ACTION_DESC);
        return;
    }
    if name == SYNTH_RENDERER {
        f.super_class = Some(HEADER_RENDERER.into());
        f.declare_method(NATIVE, "<init>", "()V");
        f.declare_method(a, "getTableCellRendererComponent", views::RENDER);
        return;
    }
    laf::declare(f, name);
    f.declare_method(a | STATIC, "createUI", laf::GET_UI);
    f.declare_method(PROTECTED | NATIVE, "installDefaults", "()V");
    f.declare_method(PROTECTED | NATIVE, "uninstallDefaults", "()V");
    if name == SYNTH {
        super::super::synth_views::extend(f, name);
        f.declare_field(PRIVATE, "prevRenderer", RENDERER_TYPE);
        return;
    }
    f.declare_method(PROTECTED | NATIVE, "installKeyboardActions", "()V");
    f.declare_method(PROTECTED | NATIVE, "uninstallKeyboardActions", "()V");
    f.declare_method(PRIVATE | NATIVE, "getSelectedColumnIndex", "()I");
    f.declare_method(NATIVE, "selectColumn", "(I)V");
    f.declare_method(NATIVE, "performHeaderKey", "(I)V");
    f.declare_field(PROTECTED, "header", HEADER_TYPE);
    f.declare_field(PROTECTED, "rendererPane", RENDERER_PANE);
    f.declare_field(PRIVATE, "selectedColumnIndex", "I");
    f.declare_field(PRIVATE, "rolloverColumn", "I");
    f.declare_method(PROTECTED | NATIVE, "getRolloverColumn", "()I");
    for (k, d) in [
        ("installUI", INSTALL),
        ("uninstallUI", INSTALL),
        ("paint", PAINT),
        ("getBaseline", BASELINE),
        ("getMinimumSize", SIZE),
        ("getPreferredSize", SIZE),
        ("getMaximumSize", SIZE),
    ] {
        f.declare_method(a, k, d);
    }
    for (k, d) in [
        ("getHeaderRenderer", RENDER_COLUMN),
        ("cellAt", "(II)I"),
        ("drawCell", DRAW),
        ("measureCell", "(III)I"),
        ("hasTitle", TITLE),
    ] {
        f.declare_method(PRIVATE | NATIVE, k, d);
    }
}
