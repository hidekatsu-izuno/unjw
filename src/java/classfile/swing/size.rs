use super::*;
pub(crate) const SIZE: &str = "javax/swing/SizeRequirements";
pub(crate) const SIZE_ARRAY: &str = "[Ljavax/swing/SizeRequirements;";
pub(crate) const FIELDS: [(&str, &str); 4] = [
    ("minimum", "I"),
    ("preferred", "I"),
    ("maximum", "I"),
    ("alignment", "F"),
];
pub(super) fn declare(f: &mut ClassFile) {
    f.interfaces.push("java/io/Serializable".into());
    for (key, ty) in FIELDS {
        f.declare_field(PUBLIC, key, ty);
    }
    for desc in ["()V", "(IIIF)V"] {
        f.declare_method(PUBLIC | NATIVE, "<init>", desc);
    }
    f.declare_method(PUBLIC | NATIVE, "toString", "()Ljava/lang/String;");
    for mode in ["Tiled", "Aligned"] {
        f.declare_method(
            PUBLIC | STATIC | NATIVE,
            &format!("get{mode}SizeRequirements"),
            &format!("({SIZE_ARRAY})L{SIZE};"),
        );
        for direction in ["", "Z"] {
            f.declare_method(
                PUBLIC | STATIC | NATIVE,
                &format!("calculate{mode}Positions"),
                &format!("(IL{SIZE};{SIZE_ARRAY}[I[I{direction})V"),
            );
        }
    }
    f.declare_method(
        PUBLIC | STATIC | NATIVE,
        "adjustSizes",
        &format!("(I{SIZE_ARRAY})[I"),
    );
}

pub(crate) const SEQUENCE: &str = "javax/swing/SizeSequence";
pub(super) fn declare_sequence(f: &mut ClassFile) {
    f.declare_field(PRIVATE, "a", "[I");
    for (name, descriptor) in [
        ("<init>", "()V"),
        ("<init>", "(I)V"),
        ("<init>", "(II)V"),
        ("<init>", "([I)V"),
        ("setSizes", "([I)V"),
        ("getSizes", "()[I"),
        ("getPosition", "(I)I"),
        ("getIndex", "(I)I"),
        ("getSize", "(I)I"),
        ("setSize", "(II)V"),
        ("insertEntries", "(III)V"),
        ("removeEntries", "(II)V"),
    ] {
        f.declare_method(PUBLIC | NATIVE, name, descriptor)
    }
}

pub(crate) const BOX_LAYOUT: &str = "javax/swing/BoxLayout";
pub(crate) const OVERLAY: &str = "javax/swing/OverlayLayout";
pub(super) fn layout(f: &mut ClassFile, axis: bool) {
    f.interfaces.extend([
        "java/awt/LayoutManager2".into(),
        "java/io/Serializable".into(),
    ]);
    f.declare_field(PRIVATE, "target", "Ljava/awt/Container;");
    f.declare_field(PRIVATE, "requests", "[I");
    let access = PUBLIC | NATIVE;
    if axis {
        for (i, name) in ["X_AXIS", "Y_AXIS", "LINE_AXIS", "PAGE_AXIS"]
            .into_iter()
            .enumerate()
        {
            let index = f.pool.entries.len() as u16;
            f.pool.entries.push(Constant::Number(Number::Int(i as i32)));
            f.declare_field(PUBLIC | STATIC | FINAL, name, "I");
            f.fields.last_mut().unwrap().constant = Some(index);
        }
        f.declare_field(PRIVATE, "axis", "I");
        f.declare_method(access | FINAL, "getAxis", "()I");
    }
    f.declare_method(
        access,
        "<init>",
        if axis {
            "(Ljava/awt/Container;I)V"
        } else {
            "(Ljava/awt/Container;)V"
        },
    );
    f.declare_method(access | FINAL, "getTarget", "()Ljava/awt/Container;");
    for (key, desc) in [
        ("invalidateLayout", "(Ljava/awt/Container;)V"),
        ("layoutContainer", "(Ljava/awt/Container;)V"),
        (
            "addLayoutComponent",
            "(Ljava/lang/String;Ljava/awt/Component;)V",
        ),
        (
            "addLayoutComponent",
            "(Ljava/awt/Component;Ljava/lang/Object;)V",
        ),
        ("removeLayoutComponent", "(Ljava/awt/Component;)V"),
        ("getLayoutAlignmentX", "(Ljava/awt/Container;)F"),
        ("getLayoutAlignmentY", "(Ljava/awt/Container;)F"),
        (
            "preferredLayoutSize",
            "(Ljava/awt/Container;)Ljava/awt/Dimension;",
        ),
        (
            "minimumLayoutSize",
            "(Ljava/awt/Container;)Ljava/awt/Dimension;",
        ),
        (
            "maximumLayoutSize",
            "(Ljava/awt/Container;)Ljava/awt/Dimension;",
        ),
    ] {
        f.declare_method(access, key, desc);
    }
}

pub(crate) const BOX: &str = "javax/swing/Box";
pub(crate) const FILLER: &str = "javax/swing/Box$Filler";
pub(crate) const SHAPE: &str = "(Ljava/awt/Dimension;Ljava/awt/Dimension;Ljava/awt/Dimension;)V";
pub(super) fn box_component(f: &mut ClassFile, filler: bool) {
    f.super_class = Some(component::COMPONENT.into());
    f.interfaces.push("javax/accessibility/Accessible".into());
    f.declare_method(
        PROTECTED | NATIVE,
        "paintComponent",
        "(Ljava/awt/Graphics;)V",
    );
    if filler {
        for name in ["<init>", "changeShape"] {
            f.declare_method(PUBLIC | NATIVE, name, SHAPE);
        }
    } else {
        f.declare_method(PUBLIC | NATIVE, "<init>", "(I)V");
        f.declare_method(PUBLIC | NATIVE, "setLayout", "(Ljava/awt/LayoutManager;)V");
        for (key, desc) in [
            ("createHorizontalBox", "()Ljavax/swing/Box;"),
            ("createVerticalBox", "()Ljavax/swing/Box;"),
            (
                "createRigidArea",
                "(Ljava/awt/Dimension;)Ljava/awt/Component;",
            ),
            ("createHorizontalStrut", "(I)Ljava/awt/Component;"),
            ("createVerticalStrut", "(I)Ljava/awt/Component;"),
            ("createGlue", "()Ljava/awt/Component;"),
            ("createHorizontalGlue", "()Ljava/awt/Component;"),
            ("createVerticalGlue", "()Ljava/awt/Component;"),
        ] {
            f.declare_method(PUBLIC | STATIC | NATIVE, key, desc);
        }
    }
}
