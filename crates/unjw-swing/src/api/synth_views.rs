//! Synth view delegates share style lifecycle and component painter entry points.
pub mod cells;
use super::{text_views::themes as t, *};
pub const LIST: &str = jlist::SYNTH;
pub const HEADER: &str = table_header::SYNTH;
pub const TABLE: &str = table_ui::SYNTH;
pub const TREE: &str = tree_ui::SYNTH;
pub fn prefix(n: &str) -> Option<&'static str> {
    match n {
        frame::desktop::SYNTH => Some("DesktopPane"),
        frame::internal::SYNTH => Some("InternalFrame"),
        combo::SYNTH => Some("ComboBox"),
        filechooser::widget::SYNTH => Some("FileChooser"),
        frame::desktop::icon::SYNTH => Some("DesktopIcon"),
        LIST => Some("List"),
        HEADER => Some("TableHeader"),
        TABLE => Some("Table"),
        TREE => Some("Tree"),
        _ => None,
    }
}
pub fn handles(n: &str, k: &str) -> bool {
    if n == frame::desktop::icon::SYNTH {
        return false;
    }
    if n == filechooser::widget::SYNTH {
        return false;
    }
    if n == combo::SYNTH || combo::synth::binding(n) {
        return n != combo::SYNTH || k != "<init>";
    }
    if matches!(n, frame::desktop::SYNTH | frame::internal::SYNTH) {
        return matches!(
            k,
            "getContext"
                | "updateStyle"
                | "clearStyle"
                | "applyStyle"
                | "paint"
                | "paintBorder"
                | "update"
                | "installDefaults"
                | "uninstallDefaults"
                | "installListeners"
                | "uninstallListeners"
                | "propertyChange"
        );
    }
    cells::binding(n)
        || prefix(n).is_some()
            && k != "<init>"
            && !(matches!(n, TABLE | HEADER)
                && matches!(k, "installDefaults" | "uninstallDefaults"))
}
pub(super) fn extend(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    let p = PROTECTED | NATIVE;
    f.interfaces.extend([
        "java/beans/PropertyChangeListener".into(),
        t::SYNTH_UI.into(),
    ]);
    f.declare_field(PRIVATE, "style", synth::STYLE_REF);
    if n == LIST {
        f.declare_method(a | STATIC, "createUI", laf::GET_UI);
    }
    if !matches!(n, TABLE | HEADER) {
        for k in ["installDefaults", "uninstallDefaults"] {
            f.declare_method(p, k, "()V");
        }
    }
    for k in ["installListeners", "uninstallListeners"] {
        f.declare_method(p, k, "()V");
    }
    for k in ["updateStyle", "clearStyle"] {
        f.declare_method(PRIVATE | NATIVE, k, button_ui::UI_ARG);
    }
    if n != HEADER {
        f.declare_method(PRIVATE | NATIVE, "applyStyle", button_ui::UI_ARG);
    }
    f.declare_method(a, "propertyChange", tree_ui::state::PROP_EVENT);
    f.declare_method(a, "getContext", t::GET_CONTEXT);
    f.declare_method(PRIVATE | NATIVE, "getContext", panel_ui::CONTEXT);
    f.declare_method(a, "paintBorder", t::PAINT_BOUNDARY);
    f.declare_method(a, "update", tree_ui::PAINT);
    if n != LIST {
        f.declare_method(a, "paint", tree_ui::PAINT);
    }
    f.declare_method(
        if n == LIST { NATIVE } else { p },
        "paint",
        t::PAINT_CONTEXT,
    );
    if n == TREE {
        use tree_ui::appearance as app;
        f.declare_method(
            NATIVE,
            "treeContext",
            "()Ljavax/swing/plaf/synth/SynthContext;",
        );
        for name in ["expandedIconWrapper", "collapsedIconWrapper"] {
            f.declare_field(PRIVATE, name, component::ICON_TYPE);
        }
        f.declare_field(PRIVATE, "padding", "I");
        f.declare_field(PRIVATE, "linesStyle", "Ljava/lang/Object;");
        for k in ["drawHorizontalLines", "drawVerticalLines"] {
            f.declare_field(PRIVATE, k, "Z");
        }
        for k in ["getExpandedIcon", "getCollapsedIcon"] {
            f.declare_method(a, k, "()Ljavax/swing/Icon;");
        }
        for (k, d) in [
            ("getRowX", "(II)I"),
            ("createDefaultCellEditor", tree_widget::editing::READ_EDITOR),
            (
                "createDefaultCellRenderer",
                tree_widget::renderer::READ_RENDERER,
            ),
            ("drawCentered", app::CENTER),
            ("paintDropLine", app::PAINT_DROP),
            ("paintExpandControl", tree_ui::ROW_PAINT),
            ("paintHorizontalLine", app::LINE),
            ("paintVerticalLine", app::LINE),
            ("paintHorizontalPartOfLeg", tree_ui::ROW_PAINT),
            ("paintVerticalPartOfLeg", tree_ui::legs::VERTICAL),
        ] {
            f.declare_method(p, k, d);
        }
    }
}
