//! Row mapping and node measurement used by tree UIs.
use super::{tree_selection as selection, tree_widget as tree, *};
pub const CACHE: &str = "javax/swing/tree/AbstractLayoutCache";
pub const DIMENSIONS: &str = "javax/swing/tree/AbstractLayoutCache$NodeDimensions";
pub const FIXED: &str = "javax/swing/tree/FixedHeightLayoutCache";
pub const VARIABLE: &str = "javax/swing/tree/VariableHeightLayoutCache";
pub const DIM_TYPE: &str = "Ljavax/swing/tree/AbstractLayoutCache$NodeDimensions;";
pub const SET_DIM: &str = "(Ljavax/swing/tree/AbstractLayoutCache$NodeDimensions;)V";
pub const GET_DIM: &str = "()Ljavax/swing/tree/AbstractLayoutCache$NodeDimensions;";
pub const MODEL_TYPE: &str = "Ljavax/swing/tree/TreeModel;";
pub const SET_MODEL: &str = "(Ljavax/swing/tree/TreeModel;)V";
pub const GET_MODEL: &str = "()Ljavax/swing/tree/TreeModel;";
pub const MEASURE: &str = "(Ljava/lang/Object;IIZLjava/awt/Rectangle;)Ljava/awt/Rectangle;";
pub const BOUNDS: &str = "(Ljavax/swing/tree/TreePath;Ljava/awt/Rectangle;)Ljava/awt/Rectangle;";
pub const CLOSEST: &str = "(II)Ljavax/swing/tree/TreePath;";
pub const ENUM: &str = "(Ljavax/swing/tree/TreePath;)Ljava/util/Enumeration;";
pub const WIDTH: &str = "(Ljava/awt/Rectangle;)I";
pub const VECTOR: &str = "Ljava/util/Vector;";
pub const GEOMETRY: &str = "(Ljavax/swing/tree/TreePath;II)Ljava/awt/Rectangle;";
pub const OPERATIONS: &[(&str, &str)] = &[
    ("isExpanded", tree::CHECK),
    ("getBounds", BOUNDS),
    ("getPathForRow", tree::AT),
    ("getRowForPath", tree::ROW),
    ("getPathClosestTo", CLOSEST),
    ("getVisiblePathsFrom", ENUM),
    ("getVisibleChildCount", tree::ROW),
    ("setExpandedState", tree::SET_STATE),
    ("getExpandedState", tree::CHECK),
    ("getRowCount", "()I"),
    ("invalidateSizes", "()V"),
    ("invalidatePathBounds", tree::PATH_ARG),
];
pub fn binding(n: &str) -> bool {
    matches!(n, CACHE | DIMENSIONS | FIXED | VARIABLE)
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    let native = PUBLIC | NATIVE;
    let abstract_class = matches!(n, CACHE | DIMENSIONS);
    if abstract_class {
        f.access |= ABSTRACT;
    }
    f.declare_method(
        if abstract_class {
            PROTECTED | NATIVE
        } else {
            native
        },
        "<init>",
        "()V",
    );
    if n == DIMENSIONS {
        f.declare_method(PUBLIC | ABSTRACT, "getNodeDimensions", MEASURE);
        return;
    }
    if n == CACHE {
        f.interfaces.push(selection::MAPPER.into());
        for (k, d) in [
            ("treeModel", MODEL_TYPE),
            ("rootVisible", "Z"),
            ("rowHeight", "I"),
            ("treeSelectionModel", tree::SELECTION_TYPE),
            ("nodeDimensions", DIM_TYPE),
        ] {
            f.declare_field(PROTECTED, k, d);
        }
        for (k, d) in [
            ("getModel", GET_MODEL),
            ("isRootVisible", "()Z"),
            ("getRowHeight", "()I"),
            ("getSelectionModel", tree::GET_SELECTION),
            ("setSelectionModel", tree::SET_SELECTION),
            ("getNodeDimensions", GET_DIM),
            ("getRowsForPaths", selection::MAP_ROWS),
        ] {
            f.declare_method(native, k, d);
        }
        f.declare_method(PROTECTED | NATIVE, "getNodeDimensions", MEASURE);
        f.declare_method(PROTECTED | NATIVE, "isFixedRowHeight", "()Z");
    } else {
        f.super_class = Some(CACHE.into());
        for key in ["visible", "expanded", "bounds"] {
            f.declare_field(PRIVATE, key, VECTOR);
        }
        f.declare_field(PRIVATE, "root", path::PATH_TYPE);
        f.declare_method(PRIVATE | NATIVE, "refreshRows", "()V");
        f.declare_method(PRIVATE | NATIVE, "appendPath", tree::PATH_ARG);
        f.declare_method(PRIVATE | NATIVE, "measureRow", GEOMETRY);
        f.declare_method(PRIVATE | NATIVE, "isVisiblePath", tree::CHECK);
        f.declare_method(PRIVATE | NATIVE, "prune", tree::SET_STATE);
    }
    for (k, d) in [
        ("setModel", SET_MODEL),
        ("setRootVisible", "(Z)V"),
        ("setRowHeight", "(I)V"),
    ] {
        f.declare_method(native, k, d);
    }
    if n != FIXED {
        for (k, d) in [
            ("setNodeDimensions", SET_DIM),
            ("getPreferredWidth", WIDTH),
            ("getPreferredHeight", "()I"),
        ] {
            f.declare_method(native, k, d);
        }
    }
    let flags = if n == CACHE {
        PUBLIC | ABSTRACT
    } else {
        native
    };
    for &(k, d) in OPERATIONS {
        f.declare_method(flags, k, d);
    }
    for (_, k) in path::FIRES {
        f.declare_method(flags, k, path::CALLBACK);
    }
}
