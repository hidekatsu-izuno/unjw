use super::*;
const METHODS: &[(&str, &str)] = &[
    ("getPreferredSize", "()Ljava/awt/Dimension;"),
    ("getFont", "()Ljava/awt/Font;"),
    ("setFont", "(Ljava/awt/Font;)V"),
    ("setBackground", "(Ljava/awt/Color;)V"),
    ("setIcon", "(Ljavax/swing/Icon;)V"),
    ("paint", "(Ljava/awt/Graphics;)V"),
    ("validate", "()V"),
    ("revalidate", "()V"),
    ("invalidate", "()V"),
    ("repaint", "()V"),
    ("repaint", "(JIIII)V"),
    ("repaint", "(Ljava/awt/Rectangle;)V"),
];
pub fn handles(k: &str) -> bool {
    matches!(
        k,
        "firePropertyChange" | "updatePaintDefaults" | "getLabelStart"
    ) || METHODS.iter().any(|&(name, _)| k == name)
}
pub(super) fn declare(f: &mut Definition) {
    for field in [
        "isDropCell",
        "drawsFocusBorderAroundIcon",
        "drawDashedFocusIndicator",
        "fillBackground",
    ] {
        f.declare_field(PRIVATE, field, "Z");
    }
    for &(k, d) in METHODS {
        f.declare_method(PUBLIC | NATIVE, k, d);
    }
    for ty in ["B", "C", "S", "I", "J", "F", "D", "Z"] {
        f.declare_method(
            PUBLIC | NATIVE,
            "firePropertyChange",
            &format!("(Ljava/lang/String;{ty}{ty})V"),
        );
    }
    f.declare_method(
        PROTECTED | NATIVE,
        "firePropertyChange",
        "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V",
    );
    f.declare_method(PRIVATE | NATIVE, "updatePaintDefaults", "()V");
    f.declare_method(PRIVATE | NATIVE, "getLabelStart", "()I");
}
