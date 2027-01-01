use super::*;
pub const COLUMN_HEADER: &str = "javax/swing/table/TableColumn$1";
pub const BORDER: &str = "Ljavax/swing/border/Border;";
pub const GET_BORDER: &str = "()Ljavax/swing/border/Border;";
const EXTRAS: &[(&str, &str)] = &[
    ("setIcon", "(Ljavax/swing/Icon;)V"),
    ("isOpaque", "()Z"),
    ("updateUI", "()V"),
    ("invalidate", "()V"),
    ("validate", "()V"),
    ("revalidate", "()V"),
    ("repaint", "()V"),
    ("repaint", "(JIIII)V"),
    ("repaint", "(Ljava/awt/Rectangle;)V"),
    ("firePropertyChange", "(Ljava/lang/String;ZZ)V"),
];
pub fn handles(owner: &str, key: &str) -> bool {
    match owner {
        COLUMN_HEADER => true,
        column::COLUMN => matches!(key, "sizeWidthToFit" | "createDefaultHeaderRenderer"),
        DEFAULT_RENDERER => {
            matches!(
                key,
                "<clinit>" | "getNoFocusBorder" | "getTableCellRendererComponent"
            ) || EXTRAS.iter().any(|&(name, _)| key == name)
        }
        _ => false,
    }
}
pub(crate) fn declare(f: &mut Definition, name: &str) {
    match name {
        COLUMN_HEADER => {
            f.access = FINAL;
            f.super_class = Some(DEFAULT_RENDERER.into());
            f.declare_method(NATIVE, "<init>", "()V");
            f.declare_method(PUBLIC | NATIVE, "getTableCellRendererComponent", RENDER);
        }
        column::COLUMN => {
            f.declare_method(PUBLIC | NATIVE, "sizeWidthToFit", "()V");
            f.declare_method(
                PROTECTED | NATIVE,
                "createDefaultHeaderRenderer",
                "()Ljavax/swing/table/TableCellRenderer;",
            );
        }
        DEFAULT_RENDERER => {
            f.declare_field(PRIVATE | STATIC | FINAL, "DEFAULT_NO_FOCUS_BORDER", BORDER);
            f.declare_field(PROTECTED | STATIC, "noFocusBorder", BORDER);
            f.declare_method(STATIC | NATIVE, "<clinit>", "()V");
            f.declare_method(PRIVATE | NATIVE, "getNoFocusBorder", GET_BORDER);
            f.declare_method(
                PROTECTED | NATIVE,
                "firePropertyChange",
                "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V",
            );
            for &(key, desc) in EXTRAS {
                f.declare_method(PUBLIC | NATIVE, key, desc);
            }
        }
        _ => unreachable!(),
    }
}
