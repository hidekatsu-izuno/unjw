//! Insets and allocation hooks shared by CompositeView and BoxView.
use super::*;
pub const FLIP: &str = "(ILjavax/swing/text/Position$Bias;)Z";
pub const EDGE: &str = "(Ljavax/swing/text/View;IIII)F";
pub const CLOSEST: &str =
    "(ILjavax/swing/text/Position$Bias;Ljava/awt/Shape;I[Ljavax/swing/text/Position$Bias;II)I";
pub const INSIDE: &str = "(Ljava/awt/Shape;)Ljava/awt/Rectangle;";
pub const AT: &str = "(ILjava/awt/Rectangle;)Ljavax/swing/text/View;";
pub const CHILD: &str = "(ILjava/awt/Rectangle;)V";
pub const TEST: &str = "(IILjava/awt/Rectangle;)Z";
pub const POINT: &str = "(IILjava/awt/Rectangle;)Ljavax/swing/text/View;";
pub const PAINT_CHILD: &str = "(Ljava/awt/Graphics;Ljava/awt/Rectangle;I)V";
pub const INSETS: [(&str, &str, &str); 4] = [
    ("top", "getTopInset", "getSpaceAbove"),
    ("left", "getLeftInset", "getLeftIndent"),
    ("bottom", "getBottomInset", "getSpaceBelow"),
    ("right", "getRightInset", "getRightIndent"),
];
pub(super) fn declare(f: &mut Definition, n: &str) {
    let p = PROTECTED | NATIVE;
    f.declare_method(p, "flipEastAndWestAtEnds", FLIP);
    if n == COMPOSITE {
        for (key, d) in [
            ("modelToView", ONE_VIEW),
            ("modelToView", highlighter::MODEL_VIEW),
            ("viewToModel", v::TO_MODEL),
            ("getNextVisualPositionFrom", v::VISUAL),
        ] {
            f.declare_method(PUBLIC | NATIVE, key, d);
        }
        for key in [
            "getNextNorthSouthVisualPositionFrom",
            "getNextEastWestVisualPositionFrom",
        ] {
            f.declare_method(p, key, v::VISUAL);
        }
        for (field, key, _) in INSETS {
            f.declare_field(PRIVATE, field, "S");
            f.declare_method(p, key, "()S");
        }
        for (k, d) in [
            ("setInsets", "(SSSS)V"),
            ("setParagraphInsets", "(Ljavax/swing/text/AttributeSet;)V"),
            ("getInsideAllocation", INSIDE),
            ("getViewIndexAtPosition", "(I)I"),
            ("getViewAtPosition", AT),
        ] {
            f.declare_method(p, k, d);
        }
        f.declare_method(PUBLIC | NATIVE, "getChildAllocation", v::ALLOC);
    } else {
        f.declare_method(p, "forwardUpdate", v::FORWARD);
        f.declare_field(PRIVATE, "validAxes", "I");
        f.declare_method(PUBLIC | NATIVE, "layoutChanged", "(I)V");
        for (k, d) in [
            ("isLayoutValid", "(I)Z"),
            ("isAllocationValid", "()Z"),
            ("paintChild", PAINT_CHILD),
        ] {
            f.declare_method(p, k, d);
        }
    }
    for (k, d) in [
        ("childAllocation", CHILD),
        ("isBefore", TEST),
        ("isAfter", TEST),
        ("getViewAtPoint", POINT),
    ] {
        f.declare_method(
            if n == COMPOSITE {
                PROTECTED | ABSTRACT
            } else {
                p
            },
            k,
            d,
        );
    }
}
