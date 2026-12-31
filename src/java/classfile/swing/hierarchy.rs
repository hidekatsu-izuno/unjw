use super::*;
pub(crate) const METHODS: &[(&str, &str)] = &[
    ("getRootPane", root::FIND_ROOT),
    (
        "getDeepestComponentAt",
        "(Ljava/awt/Component;II)Ljava/awt/Component;",
    ),
    ("updateComponentTreeUI", "(Ljava/awt/Component;)V"),
    ("getAccessibleIndexInParent", "(Ljava/awt/Component;)I"),
    ("getAccessibleChildrenCount", "(Ljava/awt/Component;)I"),
    (
        "getAccessibleChild",
        "(Ljava/awt/Component;I)Ljavax/accessibility/Accessible;",
    ),
    (
        "getAccessibleStateSet",
        "(Ljava/awt/Component;)Ljavax/accessibility/AccessibleStateSet;",
    ),
    (
        "getLocalBounds",
        "(Ljava/awt/Component;)Ljava/awt/Rectangle;",
    ),
    (
        "calculateInnerArea",
        "(Ljavax/swing/JComponent;Ljava/awt/Rectangle;)Ljava/awt/Rectangle;",
    ),
    (
        "getWindowAncestor",
        "(Ljava/awt/Component;)Ljava/awt/Window;",
    ),
    (
        "windowForComponent",
        "(Ljava/awt/Component;)Ljava/awt/Window;",
    ),
    (
        "getAncestorOfClass",
        "(Ljava/lang/Class;Ljava/awt/Component;)Ljava/awt/Container;",
    ),
    (
        "getAncestorNamed",
        "(Ljava/lang/String;Ljava/awt/Component;)Ljava/awt/Container;",
    ),
    (
        "isDescendingFrom",
        "(Ljava/awt/Component;Ljava/awt/Component;)Z",
    ),
    ("getRoot", "(Ljava/awt/Component;)Ljava/awt/Component;"),
    (
        "convertPointToScreen",
        "(Ljava/awt/Point;Ljava/awt/Component;)V",
    ),
    (
        "convertPointFromScreen",
        "(Ljava/awt/Point;Ljava/awt/Component;)V",
    ),
    ("convertPoint", CONVERT),
    (
        "convertPoint",
        "(Ljava/awt/Component;IILjava/awt/Component;)Ljava/awt/Point;",
    ),
    (
        "convertRectangle",
        "(Ljava/awt/Component;Ljava/awt/Rectangle;Ljava/awt/Component;)Ljava/awt/Rectangle;",
    ),
    ("isLeftMouseButton", "(Ljava/awt/event/MouseEvent;)Z"),
    ("isMiddleMouseButton", "(Ljava/awt/event/MouseEvent;)Z"),
    ("isRightMouseButton", "(Ljava/awt/event/MouseEvent;)Z"),
    (
        "computeStringWidth",
        "(Ljava/awt/FontMetrics;Ljava/lang/String;)I",
    ),
];
pub(crate) const CONVERT: &str =
    "(Ljava/awt/Component;Ljava/awt/Point;Ljava/awt/Component;)Ljava/awt/Point;";
pub(super) fn declare(f: &mut ClassFile) {
    for (name, desc) in HELPERS {
        f.declare_method(PRIVATE | STATIC | NATIVE, name, desc);
    }
    for &(name, desc) in METHODS {
        f.declare_method(PUBLIC | STATIC | NATIVE, name, desc);
    }
}
pub(crate) const HELPERS: [(&str, &str); 4] = [
    ("screenLocation", "(Ljava/awt/Component;)Ljava/awt/Point;"),
    ("pointX", "(Ljava/awt/Point;)I"),
    ("pointY", "(Ljava/awt/Point;)I"),
    ("refreshTree", "(Ljava/awt/Component;)V"),
];
