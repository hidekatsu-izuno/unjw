use super::*;
pub(crate) const METHODS: &[(&str, &str)] = &[
    ("getBounds", "(Ljava/awt/Rectangle;)Ljava/awt/Rectangle;"),
    ("getLocation", "(Ljava/awt/Point;)Ljava/awt/Point;"),
    ("getSize", "(Ljava/awt/Dimension;)Ljava/awt/Dimension;"),
    ("getWidth", "()I"),
    ("getHeight", "()I"),
    ("getX", "()I"),
    ("getY", "()I"),
    ("getAlignmentX", "()F"),
    ("getAlignmentY", "()F"),
    ("setAlignmentX", "(F)V"),
    ("setAlignmentY", "(F)V"),
    ("setPreferredSize", "(Ljava/awt/Dimension;)V"),
    ("setMinimumSize", "(Ljava/awt/Dimension;)V"),
    ("setMaximumSize", "(Ljava/awt/Dimension;)V"),
    ("getTopLevelAncestor", "()Ljava/awt/Container;"),
];
pub(super) fn declare(f: &mut ClassFile) {
    for &(name, desc) in METHODS {
        f.declare_method(PUBLIC | NATIVE, name, desc);
    }
    for axis in ["X", "Y"] {
        f.declare_field(PRIVATE, &format!("alignment{axis}"), "F");
        f.declare_field(PRIVATE, &format!("isAlignment{axis}Set"), "Z");
    }
    f.declare_method(
        PUBLIC | STATIC | NATIVE,
        "isLightweightComponent",
        "(Ljava/awt/Component;)Z",
    );
}
