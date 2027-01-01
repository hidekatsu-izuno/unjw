use super::*;
pub const EMPTY_MODEL: &str = "javax/swing/JTree$EmptySelectionModel";
pub const SHARED: &str = "Ljavax/swing/JTree$EmptySelectionModel;";
pub const INSTANCE: &str = "()Ljavax/swing/JTree$EmptySelectionModel;";
pub const REDIRECT: &str = "javax/swing/JTree$TreeSelectionRedirector";
pub const REDIRECT_TYPE: &str = "Ljavax/swing/JTree$TreeSelectionRedirector;";
pub const TIP: &str = "(Ljava/awt/event/MouseEvent;)Ljava/lang/String;";
const METHODS: &[(&str, &str)] = &[
    ("isLargeModel", "()Z"),
    ("setLargeModel", "(Z)V"),
    ("treeDidChange", "()V"),
    ("getToolTipText", TIP),
    ("getPreferredScrollableViewportSize", table_layout::SIZE),
    ("getScrollableBlockIncrement", table_layout::INCREMENT),
    ("getScrollableUnitIncrement", table_layout::INCREMENT),
    ("getScrollableTracksViewportWidth", "()Z"),
    ("getScrollableTracksViewportHeight", "()Z"),
];
pub fn binding(n: &str) -> bool {
    matches!(n, EMPTY_MODEL | REDIRECT)
}
pub fn handles(n: &str, k: &str) -> bool {
    binding(n)
        || n == views::TREE
            && (matches!(
                k,
                "paramString" | "addTreeSelectionListener" | "removeTreeSelectionListener"
            ) || METHODS.iter().any(|&(name, _)| k == name))
}
pub(super) fn tree(f: &mut Definition) {
    f.interfaces.push(layer::SCROLL.into());
    f.declare_field(PROTECTED, "largeModel", "Z");
    f.declare_field(PROTECTED | TRANSIENT, "selectionRedirector", REDIRECT_TYPE);
    for (k, v) in [
        ("CELL_RENDERER", "cellRenderer"),
        ("TREE_MODEL", "model"),
        ("ROOT_VISIBLE", "rootVisible"),
        ("SHOWS_ROOT_HANDLES", "showsRootHandles"),
        ("ROW_HEIGHT", "rowHeight"),
        ("CELL_EDITOR", "cellEditor"),
        ("EDITABLE", "editable"),
        ("LARGE_MODEL", "largeModel"),
        ("SELECTION_MODEL", "selectionModel"),
        ("VISIBLE_ROW_COUNT", "visibleRowCount"),
        ("INVOKES_STOP_CELL_EDITING", "invokesStopCellEditing"),
        ("SCROLLS_ON_EXPAND", "scrollsOnExpand"),
        ("TOGGLE_CLICK_COUNT", "toggleClickCount"),
        ("LEAD_SELECTION_PATH", "leadSelectionPath"),
        ("ANCHOR_SELECTION_PATH", "anchorSelectionPath"),
        ("EXPANDS_SELECTED_PATHS", "expandsSelectedPaths"),
    ] {
        string_constant(f, PUBLIC, &format!("{k}_PROPERTY"), v);
    }
    for &(k, d) in METHODS {
        f.declare_method(PUBLIC | NATIVE, k, d);
    }
    f.declare_method(PROTECTED | NATIVE, "paramString", "()Ljava/lang/String;");
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    if n == REDIRECT {
        f.interfaces
            .extend([PATH_LISTENER.into(), "java/io/Serializable".into()]);
        f.declare_field(FINAL | SYNTHETIC, "this$0", TREE_TYPE);
        f.declare_method(PROTECTED | NATIVE, "<init>", ADAPTER_CTOR);
        f.declare_method(a, "valueChanged", FIRE);
    } else {
        f.super_class = Some(tree_selection::CHOICE.into());
        f.declare_method(PROTECTED | NATIVE, "<init>", "()V");
        f.declare_field(PROTECTED | STATIC | FINAL, "sharedInstance", SHARED);
        f.declare_method(STATIC | NATIVE, "<clinit>", "()V");
        f.declare_method(a | STATIC, "sharedInstance", INSTANCE);
        for (k, d) in [
            ("setSelectionPaths", PATHS_ARG),
            ("addSelectionPaths", PATHS_ARG),
            ("removeSelectionPaths", PATHS_ARG),
            ("setSelectionMode", "(I)V"),
            ("setRowMapper", "(Ljavax/swing/tree/RowMapper;)V"),
            ("addTreeSelectionListener", tree_selection::LISTEN),
            ("removeTreeSelectionListener", tree_selection::LISTEN),
            ("addPropertyChangeListener", layer::PCL),
            ("removePropertyChangeListener", layer::PCL),
        ] {
            f.declare_method(a, k, d);
        }
    }
}
