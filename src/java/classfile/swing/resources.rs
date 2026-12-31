use super::*;
pub(crate) const RESOURCE: &str = "javax/swing/plaf/UIResource";
pub(crate) const COLOR: &str = "javax/swing/plaf/ColorUIResource";
pub(crate) const FONT: &str = "javax/swing/plaf/FontUIResource";
pub(crate) const DIMENSION: &str = "javax/swing/plaf/DimensionUIResource";
pub(crate) const INSETS: &str = "javax/swing/plaf/InsetsUIResource";
pub(crate) const ICON: &str = "javax/swing/Icon";
pub(crate) const BORDER: &str = "javax/swing/border/Border";
pub(crate) const ICON_UI: &str = "javax/swing/plaf/IconUIResource";
pub(crate) const BORDER_UI: &str = "javax/swing/plaf/BorderUIResource";
pub(crate) const EMPTY_UI: &str = "javax/swing/plaf/BorderUIResource$EmptyBorderUIResource";
pub(crate) const ABSTRACT_BORDER: &str = "javax/swing/border/AbstractBorder";
pub(crate) const EMPTY_BORDER: &str = "javax/swing/border/EmptyBorder";
pub(crate) const FACTORY: &str = "javax/swing/BorderFactory";
pub(crate) const GET_INSETS: &str = "(Ljava/awt/Component;)Ljava/awt/Insets;";
pub(crate) const FILL_INSETS: &str = "(Ljava/awt/Component;Ljava/awt/Insets;)Ljava/awt/Insets;";
pub(crate) const SIDES: [&str; 4] = ["top", "left", "bottom", "right"];
pub(crate) fn parent(name: &str) -> Option<&'static str> {
    Some(match name {
        COLOR => "java/awt/Color",
        FONT => "java/awt/Font",
        DIMENSION => "java/awt/Dimension",
        INSETS => "java/awt/Insets",
        EMPTY_UI => EMPTY_BORDER,
        _ => return None,
    })
}
pub(crate) fn binding(name: &str) -> bool {
    parent(name).is_some()
        || matches!(
            name,
            ICON_UI | BORDER_UI | ABSTRACT_BORDER | EMPTY_BORDER | FACTORY
        )
}
pub(super) fn declare(f: &mut ClassFile, name: &str) -> bool {
    let native = PUBLIC | NATIVE;
    if let Some(base) = parent(name) {
        f.super_class = Some(base.into());
        f.interfaces.push(RESOURCE.into());
        let constructors: &[&str] = match name {
            COLOR => &["(III)V", "(I)V", "(FFF)V", "(Ljava/awt/Color;)V"],
            FONT => &["(Ljava/lang/String;II)V", "(Ljava/awt/Font;)V"],
            DIMENSION => &["(II)V"],
            EMPTY_UI => &["(IIII)V", "(Ljava/awt/Insets;)V"],
            _ => &["(IIII)V"],
        };
        for desc in constructors {
            f.declare_method(native, "<init>", desc);
        }
        return true;
    }
    match name {
        RESOURCE => f.access |= ABSTRACT | INTERFACE,
        ICON | BORDER | ICON_UI | BORDER_UI | ABSTRACT_BORDER => {
            let icon = matches!(name, ICON | ICON_UI);
            let api = if icon { ICON } else { BORDER };
            let access = if name == api {
                f.access |= ABSTRACT | INTERFACE;
                PUBLIC | ABSTRACT
            } else {
                f.interfaces
                    .extend([api.into(), "java/io/Serializable".into()]);
                if name == ABSTRACT_BORDER {
                    f.access |= ABSTRACT;
                    f.declare_method(PROTECTED | NATIVE, "<init>", "()V");
                    f.declare_method(native, "getBorderInsets", FILL_INSETS);
                    f.declare_method(native, "getBaseline", "(Ljava/awt/Component;II)I");
                    f.declare_method(
                        native,
                        "getInteriorRectangle",
                        "(Ljava/awt/Component;IIII)Ljava/awt/Rectangle;",
                    );
                    f.declare_method(
                        native | STATIC,
                        "getInteriorRectangle",
                        "(Ljava/awt/Component;Ljavax/swing/border/Border;IIII)Ljava/awt/Rectangle;",
                    );
                } else {
                    f.interfaces.push(RESOURCE.into());
                    f.declare_field(PRIVATE, "delegate", &format!("L{api};"));
                    f.declare_method(native, "<init>", &format!("(L{api};)V"));
                }
                native
            };
            if icon {
                f.declare_method(
                    access,
                    "paintIcon",
                    "(Ljava/awt/Component;Ljava/awt/Graphics;II)V",
                );
                for key in ["getIconWidth", "getIconHeight"] {
                    f.declare_method(access, key, "()I");
                }
            } else {
                f.declare_method(
                    access,
                    "paintBorder",
                    "(Ljava/awt/Component;Ljava/awt/Graphics;IIII)V",
                );
                f.declare_method(access, "isBorderOpaque", "()Z");
                f.declare_method(access, "getBorderInsets", GET_INSETS);
            }
        }
        EMPTY_BORDER => {
            f.super_class = Some(ABSTRACT_BORDER.into());
            for side in SIDES {
                f.declare_field(PROTECTED, side, "I");
            }
            for desc in ["(IIII)V", "(Ljava/awt/Insets;)V"] {
                f.declare_method(native, "<init>", desc);
            }
            f.declare_method(native, "getBorderInsets", FILL_INSETS);
            f.declare_method(native, "getBorderInsets", "()Ljava/awt/Insets;");
        }
        FACTORY => {
            for desc in [
                "()Ljavax/swing/border/Border;",
                "(IIII)Ljavax/swing/border/Border;",
            ] {
                f.declare_method(native | STATIC, "createEmptyBorder", desc);
            }
        }
        _ => return false,
    }
    true
}
