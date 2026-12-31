use super::*;
pub(crate) const OCEAN: &str = "javax/swing/plaf/metal/MetalUtils$OceanDisabledButtonImageFilter";
pub(crate) const IMAGE_RESOURCE: &str = "javax/swing/internal/ImageIconUIResource";
pub(crate) const GRAY: &str = "javax/swing/GrayFilter";
pub(crate) const IMAGE_ICON: &str = "javax/swing/ImageIcon";
pub(crate) const ACCESS_ICON: &str = "javax/swing/ImageIcon$AccessibleImageIcon";
pub(crate) const ICON_TYPE: &str = "Ljavax/swing/ImageIcon;";
pub(crate) const IMAGE: &str = "Ljava/awt/Image;";
pub(crate) const OBSERVER: &str = "Ljava/awt/image/ImageObserver;";
pub(crate) const CONTEXT: &str = "Ljavax/accessibility/AccessibleContext;";
pub(crate) const LABEL: &str = "Ljava/lang/String;";
pub(crate) const TRACKER: &str = "java/awt/MediaTracker";
pub(crate) const IMAGE_PROPERTIES: [(&str, &str, &str); 3] = [
    ("image", "Image", IMAGE),
    ("description", "Description", LABEL),
    ("imageObserver", "ImageObserver", OBSERVER),
];
pub(crate) fn binding(name: &str) -> bool {
    matches!(
        name,
        IMAGE_ICON | ACCESS_ICON | GRAY | IMAGE_RESOURCE | OCEAN
    )
}
pub(super) fn declare(f: &mut ClassFile, name: &str) -> bool {
    if name == IMAGE_RESOURCE {
        f.super_class = Some(IMAGE_ICON.into());
        f.interfaces.push(super::resources::RESOURCE.into());
        for desc in ["([B)V", "(Ljava/awt/Image;)V"] {
            f.declare_method(PUBLIC | NATIVE, "<init>", desc);
        }
        return true;
    }
    if name == OCEAN {
        f.super_class = Some("java/awt/image/RGBImageFilter".into());
        f.declare_field(PRIVATE, "minimum", "I");
        f.declare_field(PRIVATE, "maximum", "I");
        f.declare_method(NATIVE, "<init>", "(II)V");
        f.declare_method(PUBLIC | NATIVE, "filterRGB", "(III)I");
        f.declare_method(
            PUBLIC | STATIC | NATIVE,
            "createDisabledImageImpl",
            "(Ljava/awt/Image;)Ljava/awt/Image;",
        );
        return true;
    }
    if name == GRAY {
        f.super_class = Some("java/awt/image/RGBImageFilter".into());
        f.declare_field(PRIVATE, "brighter", "Z");
        f.declare_field(PRIVATE, "percent", "I");
        f.declare_method(PUBLIC | NATIVE, "<init>", "(ZI)V");
        f.declare_method(PUBLIC | NATIVE, "filterRGB", "(III)I");
        for (visibility, name) in [
            (PUBLIC, "createDisabledImage"),
            (PRIVATE, "createDisabledImageImpl"),
        ] {
            f.declare_method(
                visibility | STATIC | NATIVE,
                name,
                "(Ljava/awt/Image;)Ljava/awt/Image;",
            );
        }
        return true;
    }
    if !binding(name) {
        return false;
    }
    let a = PUBLIC | NATIVE;
    f.interfaces.push("java/io/Serializable".into());
    if name == ACCESS_ICON {
        f.super_class = Some("javax/accessibility/AccessibleContext".into());
        f.interfaces
            .push("javax/accessibility/AccessibleIcon".into());
        f.declare_field(FINAL, "this$0", ICON_TYPE);
        f.declare_method(PROTECTED | NATIVE, "<init>", "(Ljavax/swing/ImageIcon;)V");
        for (key, desc) in [
            (
                "getAccessibleRole",
                "()Ljavax/accessibility/AccessibleRole;",
            ),
            (
                "getAccessibleStateSet",
                "()Ljavax/accessibility/AccessibleStateSet;",
            ),
            ("getAccessibleParent", "()Ljavax/accessibility/Accessible;"),
            ("getAccessibleIndexInParent", "()I"),
            ("getAccessibleChildrenCount", "()I"),
            ("getAccessibleChild", "(I)Ljavax/accessibility/Accessible;"),
            ("getLocale", "()Ljava/util/Locale;"),
            ("getAccessibleIconDescription", "()Ljava/lang/String;"),
            ("setAccessibleIconDescription", "(Ljava/lang/String;)V"),
            ("getAccessibleIconWidth", "()I"),
            ("getAccessibleIconHeight", "()I"),
        ] {
            f.declare_method(a, key, desc);
        }
        return true;
    }
    f.interfaces.extend([
        resources::ICON.into(),
        "javax/accessibility/Accessible".into(),
    ]);
    f.declare_field(
        PROTECTED | STATIC | FINAL,
        "component",
        "Ljava/awt/Component;",
    );
    f.declare_field(
        PROTECTED | STATIC | FINAL,
        "tracker",
        "Ljava/awt/MediaTracker;",
    );
    f.declare_field(PRIVATE, "accessibleContext", CONTEXT);
    f.declare_method(STATIC | NATIVE, "<clinit>", "()V");
    f.declare_method(a, "<init>", "()V");
    for ty in [IMAGE, LABEL, "Ljava/net/URL;", "[B"] {
        f.declare_method(a, "<init>", &format!("({ty})V"));
        f.declare_method(a, "<init>", &format!("({ty}{LABEL})V"));
    }
    for (name, prop, ty) in IMAGE_PROPERTIES {
        f.declare_field(if ty == IMAGE { TRANSIENT } else { 0 }, name, ty);
        f.declare_method(a, &format!("get{prop}"), &format!("(){ty}"));
        f.declare_method(a, &format!("set{prop}"), &format!("({ty})V"));
    }
    for (field, key) in [
        ("width", "getIconWidth"),
        ("height", "getIconHeight"),
        ("loadStatus", "getImageLoadStatus"),
    ] {
        f.declare_field(
            if field == "loadStatus" { TRANSIENT } else { 0 },
            field,
            "I",
        );
        f.declare_method(a, key, "()I");
    }
    f.declare_method(PROTECTED | NATIVE, "loadImage", "(Ljava/awt/Image;)V");
    f.declare_method(
        a | SYNCHRONIZED,
        "paintIcon",
        "(Ljava/awt/Component;Ljava/awt/Graphics;II)V",
    );
    f.declare_method(a, "toString", "()Ljava/lang/String;");
    f.declare_method(
        a,
        "getAccessibleContext",
        "()Ljavax/accessibility/AccessibleContext;",
    );
    true
}
