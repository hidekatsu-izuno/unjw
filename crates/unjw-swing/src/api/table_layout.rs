use super::*;
pub const SIZE: &str = "()Ljava/awt/Dimension;";
pub const DIM_TYPE: &str = "Ljava/awt/Dimension;";
pub const INCREMENT: &str = "(Ljava/awt/Rectangle;II)I";
pub const INDEX: &str = "(IIZ)I";
pub const BOUNDS: &str = "(IZ)J";
const PUBLIC_METHODS: &[(&str, &str)] = &[
    ("doLayout", "()V"),
    ("sizeColumnsToFit", "(I)V"),
    ("sizeColumnsToFit", "(Z)V"),
    ("getMinimumSize", SIZE),
    ("getPreferredSize", SIZE),
    ("getMaximumSize", SIZE),
    (
        "setPreferredScrollableViewportSize",
        "(Ljava/awt/Dimension;)V",
    ),
    ("getPreferredScrollableViewportSize", SIZE),
    ("getScrollableUnitIncrement", INCREMENT),
    ("getScrollableBlockIncrement", INCREMENT),
    ("getScrollableTracksViewportWidth", "()Z"),
    ("getScrollableTracksViewportHeight", "()Z"),
    ("getFillsViewportHeight", "()Z"),
    ("setFillsViewportHeight", "(Z)V"),
];
const PRIVATE_METHODS: &[(&str, &str)] = &[
    ("initializeTableViewport", "()V"),
    ("getResizingColumn", table_header::GET_COLUMN),
    ("preferredColumnSpace", "()I"),
    ("scrollIndexAt", INDEX),
    ("scrollBounds", BOUNDS),
];
pub fn handles(key: &str) -> bool {
    PUBLIC_METHODS
        .iter()
        .chain(PRIVATE_METHODS)
        .any(|&(k, _)| k == key)
}
pub(super) fn declare(f: &mut Definition) {
    f.interfaces.push("javax/swing/Scrollable".into());
    f.declare_field(PROTECTED, "preferredViewportSize", DIM_TYPE);
    f.declare_field(PRIVATE, "fillsViewportHeight", "Z");
    f.declare_field(PRIVATE | TRANSIENT, "layingOutColumns", "Z");
    for &(k, d) in PUBLIC_METHODS {
        f.declare_method(PUBLIC | NATIVE, k, d);
    }
    for &(k, d) in PRIVATE_METHODS {
        f.declare_method(PRIVATE | NATIVE, k, d);
    }
}
